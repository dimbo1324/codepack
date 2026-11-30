//! Windows console tools print in the OEM code page (cp866 on a Russian system), so run
//! directly their Cyrillic comes back as replacement characters, and a name read from
//! their output cannot be passed back to them. Run under the PowerShell wrapper instead,
//! which switches the console to UTF-8 first; reading the OEM page itself would need an FFI
//! call, which belongs to `homedeck-system` only.

use std::path::Path;

use super::CommandSpec;
use super::powershell::{encoded, preamble};

/// Console tools whose text output follows the console code page. `wsl` is left out: it
/// writes UTF-16, which [`super::decode`] already handles.
const OEM_TOOLS: &[&str] = &[
    "netsh", "reg", "route", "net", "cmdkey", "powercfg", "whoami", "gpresult", "dism",
];

pub(super) fn is_oem_tool(program: &str) -> bool {
    // A Windows path, split here because `Path` honours a backslash only on Windows.
    let file = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let name = Path::new(file)
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_ascii_lowercase());
    name.is_some_and(|name| OEM_TOOLS.contains(&name.as_str()))
}

/// The Windows copy of the tool. A same-named program earlier on `PATH` (Git for Windows
/// puts its own `whoami` first, for one) answers differently and is not what is meant.
pub(super) fn system32(program: &str) -> Option<std::path::PathBuf> {
    let stem = Path::new(program).file_stem()?;
    let path = Path::new(&std::env::var_os("SystemRoot")?)
        .join("System32")
        .join(stem)
        .with_extension("exe");
    path.is_file().then_some(path)
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// `spec` run through the UTF-8 PowerShell wrapper, keeping its exit code, environment,
/// working directory and timeout. `executable` is where the tool was found.
pub(super) fn wrap(spec: &CommandSpec, executable: &Path) -> CommandSpec {
    let args: Vec<String> = spec.args.iter().map(|arg| quote(arg)).collect();
    let script = format!(
        "{}$a = @({});$o = & {} @a | Out-String -Width 4096;$c = $LASTEXITCODE;\
[Console]::Out.Write($o);exit $c",
        preamble(),
        args.join(","),
        quote(&executable.display().to_string()),
    );
    let mut wrapped = encoded(&script);
    wrapped.env.clone_from(&spec.env);
    wrapped.env_remove.clone_from(&spec.env_remove);
    wrapped.cwd.clone_from(&spec.cwd);
    wrapped.timeout = spec.timeout;
    wrapped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_console_tools_are_recognised_by_name_not_path() {
        assert!(is_oem_tool("netsh"));
        assert!(is_oem_tool(r"C:\Windows\System32\REG.exe"));
        assert!(!is_oem_tool("wsl"));
        assert!(!is_oem_tool("git"));
    }

    #[test]
    fn a_wrapped_command_keeps_its_limits_and_travels_encoded() {
        let mut spec = CommandSpec::new("reg", &["export", "HKCU\\Software\\O'Neil", "x.reg"])
            .with_timeout(std::time::Duration::from_secs(7));
        spec.cwd = Some("work".into());
        spec.env.push(("A".into(), "b".into()));
        let wrapped = wrap(&spec, Path::new(r"C:\Windows\System32\reg.exe"));
        assert!(wrapped.args.iter().any(|arg| arg == "-EncodedCommand"));
        assert_eq!(wrapped.timeout, spec.timeout);
        assert_eq!(wrapped.cwd, spec.cwd);
        assert_eq!(wrapped.env, spec.env);
        assert!(wrapped.args.iter().all(|arg| !arg.contains("export")));
    }

    #[test]
    fn arguments_are_single_quoted_with_the_quote_doubled() {
        assert_eq!(quote("O'Neil"), "'O''Neil'");
    }
}
