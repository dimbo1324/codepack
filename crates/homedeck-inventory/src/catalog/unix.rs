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

/// Copies `path` into `backup/<category>` when it exists.
pub(super) fn copy_if_present(ctx: &mut Ctx<'_>, category: &str, path: &Path) {
    if path.is_file() {
        ctx.copy_file_to(category, path, None);
    }
}
