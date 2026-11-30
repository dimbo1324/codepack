//! Helpers and collectors shared by macOS and Linux.

use std::fs;
use std::path::Path;

use crate::ctx::Ctx;
use crate::error::SectionResult;
use crate::exec::CommandSpec;
use crate::sources::UserDirs;

/// A command's output, reduced to the lines that mention any of `patterns` (the first
/// line is kept as a header). For tools that only print everything.
pub(super) fn show_matching(
    ctx: &mut Ctx<'_>,
    label: &str,
    program: &str,
    args: &[&str],
    patterns: &[&str],
) {
    let output = ctx.run(&CommandSpec::new(program, args));
    ctx.heading(label);
    if !output.usable() {
        ctx.note(&format!(
            "{program} gave no answer (not installed, or it needs more rights)"
        ));
        return;
    }
    let mut lines = output.stdout.lines();
    if let Some(header) = lines.next() {
        ctx.line(header);
    }
    let mut any = false;
    for line in lines {
        let lower = line.to_lowercase();
        if patterns.iter().any(|p| lower.contains(&p.to_lowercase())) {
            ctx.line(line);
            any = true;
        }
    }
    if !any {
        ctx.note("nothing matched");
    }
}

/// A text file's content under `label`; a missing file is a note, not a failure.
pub(super) fn show_file(ctx: &mut Ctx<'_>, label: &str, path: &str) {
    ctx.heading(label);
    match fs::read_to_string(path) {
        Ok(text) => {
            ctx.ok_step();
            ctx.line(text.trim_end());
        }
        Err(_) => ctx.note(&format!("{path} is not present or not readable")),
    }
}

pub(super) fn user_folders(ctx: &mut Ctx<'_>) -> SectionResult {
    let Some(dirs) = UserDirs::current(ctx.os()) else {
        ctx.note("the user's home folder could not be found");
        return Ok(());
    };
    ctx.ok_step();
    for name in [
        "Desktop",
        "Documents",
        "Downloads",
        "Pictures",
        "Music",
        "Movies",
        "Videos",
    ] {
        let path = dirs.home.join(name);
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_symlink() => ctx.line(&format!(
                "{name}: a link to {}",
                fs::read_link(&path).map_or_else(|_| "?".into(), |t| t.display().to_string())
            )),
            Ok(_) => ctx.line(&format!("{name}: {}", path.display())),
            Err(_) => {}
        }
    }
    if dirs
        .home
        .join("Library/Mobile Documents/com~apple~CloudDocs")
        .is_dir()
    {
        ctx.note("iCloud Drive is present: Desktop and Documents may be synchronised there");
    }
    show_file(
        ctx,
        "XDG user directories",
        &dirs
            .roaming_data
            .join("user-dirs.dirs")
            .display()
            .to_string(),
    );
    Ok(())
}

pub(super) fn shell_environment(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.line(&format!(
        "login shell: {}",
        std::env::var("SHELL").unwrap_or_default()
    ));
    show_file(ctx, "/etc/shells", "/etc/shells");
    for (shell, args) in [
        ("bash", "--version"),
        ("zsh", "--version"),
        ("fish", "--version"),
        ("pwsh", "--version"),
    ] {
        if ctx.has_tool(shell) {
            let output = ctx.run(&CommandSpec::new(shell, &[args]));
            if let Some(first) = output.stdout.lines().next() {
                ctx.line(first);
            }
        }
    }
    Ok(())
}

/// Copies `path` into `backup/<category>` when it exists, through the credential check:
/// a file that holds credentials goes to `SECRETS/` or nowhere.
pub(super) fn copy_if_present(ctx: &mut Ctx<'_>, category: &str, path: &Path) {
    if let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned())
        && path.is_file()
    {
        ctx.copy_config(category, path, &name);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::ctx::Env;
    use crate::ctx::tests::Fixture;
    use crate::os::Os;

    #[test]
    fn a_system_file_with_a_credential_is_not_copied_into_the_readable_backup() {
        let fixture = Fixture::new(false);
        let env = Env {
            os: Os::current(),
            elevated: false,
            runner: &crate::exec::SystemRunner,
            layout: &fixture.layout,
            options: &fixture.options,
        };
        let mut ctx = Ctx::new(&env, &fixture.cancel, Duration::from_secs(20));
        let leaky = fixture.dir.path().join("sources.list");
        fs::write(
            &leaky,
            "deb https://bob:pw-0007-secret@repo.example/ stable main\n",
        )
        .unwrap();
        let plain = fixture.dir.path().join("exports");
        fs::write(&plain, "/srv 10.0.0.0/24(ro)\n").unwrap();

        copy_if_present(&mut ctx, "packages", &leaky);
        copy_if_present(&mut ctx, "packages", &plain);

        assert!(
            !fixture
                .layout
                .backup("packages")
                .join("sources.list")
                .exists()
        );
        assert!(fixture.layout.backup("packages").join("exports").is_file());
        assert!(!ctx.harvest().text.contains("pw-0007-secret"));
    }
}
