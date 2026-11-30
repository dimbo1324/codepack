//! Developer tools, listed the same way on every OS. Each runs only the tool's own local
//! listing: no update check, no index refresh, no download.

use std::fs;
use std::path::PathBuf;

use crate::ctx::Ctx;
use crate::error::SectionResult;
use crate::exec::CommandSpec;
use crate::os::Os;
use crate::safety::safe_name;

/// `program args`, shown under `label`; a missing tool is noted, not failed.
fn show(ctx: &mut Ctx<'_>, label: &str, program: &str, args: &[&str]) -> bool {
    ctx.show(label, &CommandSpec::new(program, args))
}

/// The first line a tool prints, from either stream: compilers answer on stderr.
fn banner(ctx: &mut Ctx<'_>, program: &str, args: &[&str]) {
    if !ctx.has_tool(program) {
        return;
    }
    let output = ctx.run(&CommandSpec::new(program, args));
    let first = output
        .stdout
        .lines()
        .chain(output.stderr.lines())
        .map(str::trim)
        .find(|line| !line.is_empty());
    match first {
        Some(line) => ctx.line(&format!("{program} : {line}")),
        None => ctx.line(&format!("{program} : no version printed")),
    }
}

pub(crate) fn git(ctx: &mut Ctx<'_>) -> SectionResult {
    if !ctx.has_tool("git") {
        ctx.note("Git is not installed or not on PATH");
        return Ok(());
    }
    show(ctx, "version", "git", &["--version"]);
    show(
        ctx,
        "global configuration",
        "git",
        &["config", "--global", "--list"],
    );
    Ok(())
}

pub(crate) fn go(ctx: &mut Ctx<'_>) -> SectionResult {
    if !ctx.has_tool("go") {
        ctx.note("Go is not installed or not on PATH");
        return Ok(());
    }
    show(ctx, "version", "go", &["version"]);
    let Some(gopath) = ctx.cmd_data("go", &["env", "GOPATH"]) else {
        return Ok(());
    };
    let first = gopath
        .trim()
        .split(if cfg!(windows) { ';' } else { ':' })
        .next()
        .unwrap_or("")
        .to_string();
    ctx.line(&format!("GOPATH: {first}"));
    let bin = PathBuf::from(first).join("bin");
    if let Ok(entries) = fs::read_dir(&bin) {
        ctx.heading("Installed Go tools (go install ...@latest)");
        let mut names: Vec<String> = entries
            .flatten()
            .map(|e| {
                format!(
                    "{}  {} bytes",
                    e.file_name().to_string_lossy(),
                    e.metadata().map_or(0, |m| m.len())
                )
            })
            .collect();
        names.sort();
        for name in names {
            ctx.line(&name);
        }
    }
    Ok(())
}

pub(crate) fn rust(ctx: &mut Ctx<'_>) -> SectionResult {
    if ctx.has_tool("rustup") {
        show(ctx, "rustup", "rustup", &["--version"]);
        show(ctx, "toolchains", "rustup", &["toolchain", "list"]);
        show(ctx, "targets", "rustup", &["target", "list", "--installed"]);
        show(
            ctx,
            "components",
            "rustup",
            &["component", "list", "--installed"],
        );
    } else {
        ctx.note("rustup was not found");
    }
    if ctx.has_tool("cargo") {
        show(ctx, "cargo install --list", "cargo", &["install", "--list"]);
    }
    Ok(())
}

pub(crate) fn cpp_toolchain(ctx: &mut Ctx<'_>) -> SectionResult {
    for tool in [
        "gcc",
        "g++",
        "clang",
        "clang++",
        "cmake",
        "ninja",
        "make",
        "mingw32-make",
    ] {
        banner(ctx, tool, &["--version"]);
    }
    if ctx.os() == Os::Windows {
        banner(ctx, "cl", &[]);
    }
    if ctx.os() == Os::Macos {
        show(ctx, "Xcode command line tools", "xcode-select", &["-p"]);
        show(ctx, "Xcode", "xcodebuild", &["-version"]);
    }
    if ctx.has_tool("vcpkg") {
        show(ctx, "vcpkg list", "vcpkg", &["list"]);
    }
    ctx.ok_step();
    Ok(())
}

pub(crate) fn dotnet(ctx: &mut Ctx<'_>) -> SectionResult {
    if ctx.has_tool("dotnet") {
        show(ctx, "SDKs", "dotnet", &["--list-sdks"]);
        show(ctx, "runtimes", "dotnet", &["--list-runtimes"]);
        show(ctx, "global tools", "dotnet", &["tool", "list", "-g"]);
    } else {
        ctx.note("the dotnet command was not found");
    }
    if ctx.os() == Os::Windows {
        ctx.ps(
            ".NET Framework versions",
            r"Get-ChildItem 'HKLM:\SOFTWARE\Microsoft\NET Framework Setup\NDP' -Recurse -ErrorAction SilentlyContinue |
  Get-ItemProperty -Name Version, Release -ErrorAction SilentlyContinue |
  Where-Object { $_.PSChildName -match '^(?!S)\p{L}' } |
  Select-Object PSChildName, Version, Release | Format-Table -AutoSize",
        );
    }
    Ok(())
}

pub(crate) fn node(ctx: &mut Ctx<'_>) -> SectionResult {
    if ctx.has_tool("node") {
        show(ctx, "node", "node", &["--version"]);
    }
    if ctx.has_tool("npm") {
        show(
            ctx,
            "npm global packages",
            "npm",
            &["list", "-g", "--depth=0"],
        );
    } else {
        ctx.note("npm is not installed or not on PATH");
    }
    if ctx.has_tool("nvm") {
        show(ctx, "nvm list", "nvm", &["list"]);
    }
    if ctx.has_tool("pnpm") {
        show(ctx, "pnpm global packages", "pnpm", &["list", "-g"]);
    }
    if ctx.has_tool("yarn") {
        show(ctx, "yarn", "yarn", &["--version"]);
    }
    Ok(())
}

pub(crate) fn python(ctx: &mut Ctx<'_>) -> SectionResult {
    if ctx.has_tool("py") {
        show(ctx, "py launcher (py -0p)", "py", &["-0p"]);
    }
    if ctx.has_tool("pyenv") {
        show(ctx, "pyenv versions", "pyenv", &["versions"]);
    }
    let mut interpreters: Vec<PathBuf> = ["python3", "python"]
        .iter()
        .filter_map(|name| ctx.tool(name))
        // The Microsoft Store stubs open the Store instead of running Python.
        .filter(|path| !path.to_string_lossy().contains("WindowsApps"))
        .filter_map(|path| fs::canonicalize(&path).ok().or(Some(path)))
        .collect();
    interpreters.sort();
    interpreters.dedup();
    for interpreter in interpreters {
        ctx.check()?;
        let program = interpreter.display().to_string();
        ctx.heading(&program);
        show(ctx, "", &program, &["--version"]);
        show(
            ctx,
            "pip list",
            &program,
            &["-m", "pip", "list", "--disable-pip-version-check"],
        );
        if let Some(freeze) = ctx.cmd_data(
            &program,
            &["-m", "pip", "freeze", "--disable-pip-version-check"],
        ) {
            let name = format!("pip_{}.txt", safe_name(&program));
            ctx.write_data_file("configs", &name, &freeze);
            ctx.note("restore with: python -m pip install -r <that file>");
        }
    }
    if ctx.has_tool("pipx") {
        show(ctx, "pipx list", "pipx", &["list"]);
    }
    Ok(())
}

pub(crate) fn vscode(ctx: &mut Ctx<'_>) -> SectionResult {
    if !ctx.has_tool("code") {
        ctx.note("the VS Code command-line launcher (code) is not on PATH");
        return Ok(());
    }
    if let Some(list) = ctx.cmd_data("code", &["--list-extensions", "--show-versions"]) {
        ctx.line(list.trim_end());
        let plain: Vec<&str> = list
            .lines()
            .map(|line| line.split('@').next().unwrap_or(line))
            .collect();
        ctx.write_backup(
            "configs",
            "vscode-extensions.txt",
            plain.join("\n").as_bytes(),
        );
        ctx.note(
            "restore with: each line of vscode-extensions.txt passed to `code --install-extension`",
        );
    }
    Ok(())
}

pub(crate) fn docker(ctx: &mut Ctx<'_>) -> SectionResult {
    if !ctx.has_tool("docker") {
        ctx.note("the Docker command-line client was not found");
        return Ok(());
    }
    for (label, args) in [
        ("images", &["images"][..]),
        ("containers", &["ps", "-a"][..]),
        (
            "volumes (databases and other data may live here)",
            &["volume", "ls"][..],
        ),
        ("disk use", &["system", "df", "-v"][..]),
    ] {
        ctx.show(label, &local_docker(args));
    }
    Ok(())
}

/// A `docker` call pinned to the engine of this computer: a remote `DOCKER_HOST` or a
/// remote context in the user's configuration would make it talk over the network.
pub(super) fn local_docker(args: &[&str]) -> CommandSpec {
    let mut spec = CommandSpec::new("docker", args);
    spec.env_remove = ["DOCKER_HOST", "DOCKER_TLS_VERIFY", "DOCKER_CERT_PATH"]
        .map(String::from)
        .to_vec();
    spec.env
        .push(("DOCKER_CONTEXT".to_string(), "default".to_string()));
    spec
}

#[cfg(test)]
mod tests {
    use super::local_docker;

    #[test]
    fn docker_is_pinned_to_the_local_engine() {
        let spec = local_docker(&["ps"]);
        assert!(spec.env_remove.iter().any(|name| name == "DOCKER_HOST"));
        assert!(
            spec.env
                .contains(&("DOCKER_CONTEXT".to_string(), "default".to_string()))
        );
    }
}
