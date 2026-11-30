//! Sections that read a few well-known files and folders in this process.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use homedeck_core::time::UtcDateTime;

use crate::ctx::Ctx;
use crate::error::{SectionError, SectionResult};
use crate::os::Os;
use crate::sources::UserDirs;

fn dirs_of(ctx: &Ctx<'_>) -> Result<UserDirs, SectionError> {
    UserDirs::current(ctx.os())
        .ok_or_else(|| SectionError::failed("the user's home folder could not be found"))
}

fn modified(path: &Path) -> String {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or_else(
            || "unknown".to_string(),
            |d| UtcDateTime::from_unix_seconds(d.as_secs() as i64).format_human_utc(),
        )
}

pub(crate) fn hosts_file(ctx: &mut Ctx<'_>) -> SectionResult {
    let path = if ctx.os() == Os::Windows {
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
            .join("System32")
            .join("drivers")
            .join("etc")
            .join("hosts")
    } else {
        PathBuf::from("/etc/hosts")
    };
    match fs::read_to_string(&path) {
        Ok(text) => {
            ctx.ok_step();
            ctx.line(text.trim_end());
            ctx.heading("Backup");
            ctx.copy_file_to("network", &path, Some("hosts"));
            ctx.note("restore by copying the file back to its place with administrator rights");
        }
        Err(error) => ctx.fail_step(&format!("hosts file: {}", error.kind())),
    }
    Ok(())
}

pub(crate) fn ssh_keys(ctx: &mut Ctx<'_>) -> SectionResult {
    let ssh = dirs_of(ctx)?.ssh_dir();
    let Ok(entries) = fs::read_dir(&ssh) else {
        ctx.note("no .ssh folder");
        return Ok(());
    };
    ctx.ok_step();
    let mut rows: Vec<(String, u64, String)> = entries
        .flatten()
        .map(|entry| {
            let meta = entry.metadata().ok();
            (
                entry.file_name().to_string_lossy().into_owned(),
                meta.map_or(0, |m| m.len()),
                modified(&entry.path()),
            )
        })
        .collect();
    rows.sort();
    for (name, size, when) in rows {
        ctx.line(&format!("{name:<40} {size:>8} bytes  {when}"));
    }
    ctx.note("only names are listed: the keys are not copied; move the .ssh folder by hand to encrypted storage");
    Ok(())
}

pub(crate) fn fonts(ctx: &mut Ctx<'_>) -> SectionResult {
    let dirs = dirs_of(ctx)?;
    let (system, user): (Vec<PathBuf>, Vec<PathBuf>) = match ctx.os() {
        Os::Windows => (
            vec![
                PathBuf::from(
                    std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()),
                )
                .join("Fonts"),
            ],
            vec![
                dirs.local_data
                    .join("Microsoft")
                    .join("Windows")
                    .join("Fonts"),
            ],
        ),
        Os::Macos => (
            vec![
                PathBuf::from("/Library/Fonts"),
                PathBuf::from("/System/Library/Fonts"),
            ],
            vec![dirs.home.join("Library").join("Fonts")],
        ),
        Os::Linux => (
            vec![
                PathBuf::from("/usr/share/fonts"),
                PathBuf::from("/usr/local/share/fonts"),
            ],
            vec![dirs.local_data.join("fonts"), dirs.home.join(".fonts")],
        ),
    };
    ctx.heading("System fonts (not copied: they come with the system)");
    for directory in &system {
        let count = fs::read_dir(directory).map_or(0, |d| d.flatten().count());
        ctx.line(&format!("{}: {count} entries", directory.display()));
    }
    ctx.heading("Fonts installed for this user only (copied)");
    for directory in user.iter().filter(|d| d.is_dir()) {
        ctx.check()?;
        for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
            ctx.line(&entry.file_name().to_string_lossy());
        }
        ctx.copy_tree_to("fonts", directory, "user_fonts");
    }
    ctx.ok_step();
    Ok(())
}

/// Relative to the home folder.
const HOME_FILES: &[&str] = &[
    ".gitconfig",
    ".gitignore_global",
    ".wslconfig",
    ".npmrc",
    ".yarnrc",
    ".cargo/config.toml",
    ".cargo/config",
    ".ssh/config",
    ".config/go/env",
    ".bashrc",
    ".bash_profile",
    ".profile",
    ".zshrc",
    ".zprofile",
    ".vimrc",
    ".tmux.conf",
    ".config/pip/pip.conf",
    ".pip/pip.conf",
    ".config/git/config",
    ".config/git/ignore",
    ".config/Code/User/settings.json",
    ".config/Code/User/keybindings.json",
];

pub(crate) fn config_backup(ctx: &mut Ctx<'_>) -> SectionResult {
    let dirs = dirs_of(ctx)?;
    ctx.note("files with credentials (tokens in .npmrc, .git-credentials and the like) are not copied into backup/; they go to SECRETS/ only when secrets are included");
    let mut files: Vec<PathBuf> = HOME_FILES.iter().map(|rel| dirs.home.join(rel)).collect();
    match ctx.os() {
        Os::Windows => {
            let r = &dirs.roaming_data;
            files.push(r.join("go").join("env"));
            files.push(r.join("pip").join("pip.ini"));
            files.push(r.join("Code").join("User").join("settings.json"));
            files.push(r.join("Code").join("User").join("keybindings.json"));
            files.push(
                dirs.local_data
                    .join("Packages")
                    .join("Microsoft.WindowsTerminal_8wekyb3d8bbwe")
                    .join("LocalState")
                    .join("settings.json"),
            );
            for shell in ["WindowsPowerShell", "PowerShell"] {
                for name in ["profile.ps1", "Microsoft.PowerShell_profile.ps1"] {
                    files.push(dirs.home.join("Documents").join(shell).join(name));
                }
            }
        }
        Os::Macos => {
            let code = dirs.local_data.join("Code").join("User");
            files.push(code.join("settings.json"));
            files.push(code.join("keybindings.json"));
        }
        Os::Linux => {}
    }
    files.sort();
    files.dedup();
    for file in files {
        ctx.check()?;
        if !file.exists() {
            continue;
        }
        let relative = file.strip_prefix(&dirs.home).unwrap_or(&file);
        let flat = relative
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("_");
        ctx.copy_config("configs", &file, &flat);
    }
    let snippets = dirs.roaming_data.join("Code").join("User").join("snippets");
    let snippets = if snippets.is_dir() {
        snippets
    } else {
        dirs.local_data.join("Code").join("User").join("snippets")
    };
    if snippets.is_dir() {
        ctx.copy_tree_to("configs", &snippets, "vscode_snippets");
    }
    ctx.ok_step();
    Ok(())
}
