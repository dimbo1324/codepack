//! Data that is easy to lose in a move: mail archives, password databases, game saves,
//! and git repositories with work that exists nowhere else.

use std::fs;
use std::path::{Path, PathBuf};

use crate::ctx::{Ctx, is_link};
use crate::error::{SectionError, SectionResult};
use crate::exec::CommandSpec;
use crate::os::Os;
use crate::sources::UserDirs;

const MAX_DEPTH: usize = 10;
const MAX_REPOS_CHECKED: usize = 400;

/// Directory names never entered: system trees, package caches and build output.
const SKIP: &[&str] = &[
    "node_modules",
    "$Recycle.Bin",
    "System Volume Information",
    "Windows",
    "Windows.old",
    "$WINDOWS.~BT",
    "$WinREAgent",
    "Program Files",
    "Program Files (x86)",
    "ProgramData",
    "AppData",
    "Users",
    "Recovery",
    "PerfLogs",
    "MSOCache",
    "OneDriveTemp",
    ".rustup",
    ".cargo",
    ".nuget",
    ".gradle",
    ".m2",
    "target",
    ".venv",
    "venv",
    "__pycache__",
    ".cache",
    "vendor",
    "bower_components",
    ".idea",
    ".vs",
    "Library",
    ".Trash",
    ".local",
];

/// Skipped only at the top of a searched root: system trees, which a project folder deeper
/// down may legitimately share a name with.
const ROOT_SKIP: &[&str] = &[
    "proc",
    "sys",
    "dev",
    "usr",
    "lib",
    "lib64",
    "bin",
    "sbin",
    "etc",
    "var",
    "run",
    "boot",
    "snap",
    "opt",
    "System",
    "Applications",
    "private",
    "cores",
];

#[derive(Default)]
pub(super) struct Found {
    pub pst: Vec<PathBuf>,
    pub kdbx: Vec<PathBuf>,
    pub repos: Vec<PathBuf>,
}

pub(crate) fn easy_to_lose_data(ctx: &mut Ctx<'_>) -> SectionResult {
    let Some(dirs) = UserDirs::current(ctx.os()) else {
        return Err(SectionError::failed(
            "the user's home folder could not be found",
        ));
    };
    let fixed = (ctx.os() == Os::Windows)
        .then(|| fixed_drive_letters(ctx))
        .flatten();
    let roots = search_roots(ctx.os(), &dirs, fixed.as_deref());
    ctx.line(&format!(
        "Searched: {}",
        roots
            .iter()
            .map(|r| r.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    ));
    let mut found = Found::default();
    let result_root = ctx.result_root().to_path_buf();
    for root in &roots {
        walk(ctx, root, &result_root, &mut found)?;
    }
    ctx.ok_step();
    found.pst.sort();
    found.pst.dedup();
    found.kdbx.sort();
    found.kdbx.dedup();
    found.repos.sort();
    found.repos.dedup();

    ctx.heading("Outlook mail archives (.pst)");
    list_files(ctx, &found.pst);
    ctx.heading("KeePass password databases (.kdbx)");
    list_files(ctx, &found.kdbx);
    ctx.heading("Game saves (usual places)");
    game_saves(ctx, &dirs);
    ctx.heading("Git repositories: uncommitted changes, unpushed commits, stashes");
    repositories(ctx, &found.repos)
}

/// File systems of network shares and optical media: never searched.
const NOT_LOCAL_FILE_SYSTEMS: &[&str] = &[
    "nfs",
    "nfs4",
    "cifs",
    "smb",
    "smb2",
    "smb3",
    "smbfs",
    "afpfs",
    "webdav",
    "davfs",
    "9p",
    "sshfs",
    "fuse.sshfs",
    "fuse.rclone",
    "afs",
    "ceph",
    "glusterfs",
    "lustre",
    "ncpfs",
    "cdfs",
    "iso9660",
    "udf",
];

/// Whether a mounted volume is a local disk worth searching beyond the home folder. On
/// Windows `fixed` lists the drive letters of fixed disks (`None` when it could not be
/// read, which leaves only the home folder); removable media and network drives are not
/// among them. Linux and macOS do not report removability, so removable-media mount
/// points (`/media`, `/run/media`) are left out and network file systems are filtered by
/// type.
fn volume_wanted(os: Os, mount: &str, file_system: Option<&str>, fixed: Option<&[String]>) -> bool {
    if file_system
        .is_some_and(|name| NOT_LOCAL_FILE_SYSTEMS.contains(&name.to_ascii_lowercase().as_str()))
    {
        return false;
    }
    match os {
        Os::Windows => fixed.is_some_and(|letters| {
            letters.iter().any(|letter| {
                mount
                    .to_ascii_uppercase()
                    .starts_with(&letter.to_ascii_uppercase())
            })
        }),
        Os::Macos => mount.starts_with("/Volumes/"),
        Os::Linux => mount.starts_with("/mnt/"),
    }
}

fn fixed_drive_letters(ctx: &mut Ctx<'_>) -> Option<Vec<String>> {
    let text = ctx.ps_data("(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3').DeviceID")?;
    Some(
        text.lines()
            .map(str::trim)
            .filter(|line| line.len() == 2 && line.ends_with(':'))
            .map(str::to_string)
            .collect(),
    )
}

fn search_roots(os: Os, dirs: &UserDirs, fixed: Option<&[String]>) -> Vec<PathBuf> {
    let mut roots = vec![dirs.home.clone()];
    if os == Os::Windows {
        roots.push(dirs.local_data.join("Microsoft").join("Outlook"));
    }
    if let Ok(volumes) = homedeck_system::list_volumes() {
        for volume in volumes {
            if volume_wanted(
                os,
                &volume.mount_point,
                volume.file_system.as_deref(),
                fixed,
            ) {
                roots.push(PathBuf::from(&volume.mount_point));
            }
        }
    }
    roots.sort();
    roots.dedup();
    roots.retain(|root| root.is_dir());
    roots
}

fn walk(ctx: &Ctx<'_>, root: &Path, skip_root: &Path, found: &mut Found) -> SectionResult {
    let mut pending = vec![(root.to_path_buf(), 0usize)];
    while let Some((directory, level)) = pending.pop() {
        ctx.check()?;
        if directory.starts_with(skip_root) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if is_link(&metadata) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if metadata.is_file() {
                match Path::new(&name)
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .as_deref()
                {
                    Some("pst") => found.pst.push(entry.path()),
                    Some("kdbx") => found.kdbx.push(entry.path()),
                    _ => {}
                }
            } else if metadata.is_dir() {
                if name == ".git" {
                    found.repos.push(directory.clone());
                } else if level < MAX_DEPTH
                    && !SKIP.contains(&name.as_str())
                    && !(level == 0 && ROOT_SKIP.contains(&name.as_str()))
                {
                    pending.push((entry.path(), level + 1));
                }
            }
        }
    }
    Ok(())
}

fn list_files(ctx: &mut Ctx<'_>, files: &[PathBuf]) {
    if files.is_empty() {
        ctx.line("none found");
    }
    for file in files {
        let size = fs::metadata(file).map_or(0, |m| m.len());
        ctx.line(&format!(
            "{}  ({} MB)",
            file.display(),
            size / (1024 * 1024)
        ));
    }
}

fn game_saves(ctx: &mut Ctx<'_>, dirs: &UserDirs) {
    let home = &dirs.home;
    let mut places = vec![
        home.join("Saved Games"),
        home.join("Documents").join("My Games"),
        home.join(".minecraft").join("saves"),
        dirs.roaming_data.join(".minecraft").join("saves"),
        dirs.roaming_data.join("minecraft").join("saves"),
        dirs.local_data.join("Steam").join("userdata"),
        home.join(".steam").join("steam").join("userdata"),
        home.join(".local")
            .join("share")
            .join("Steam")
            .join("userdata"),
    ];
    if let Some(program_files) = std::env::var_os("ProgramFiles(x86)") {
        places.push(PathBuf::from(program_files).join("Steam").join("userdata"));
    }
    places.sort();
    places.dedup();
    let mut any = false;
    for place in places.into_iter().filter(|p| p.is_dir()) {
        any = true;
        ctx.line(&format!(
            "{}  -  {:.2} GB",
            place.display(),
            directory_bytes(ctx, &place) as f64 / 1_073_741_824.0
        ));
    }
    if !any {
        ctx.line("none found in the usual places");
    }
    ctx.note("many games keep saves in Documents or in the program-data folders under the studio's name: check by hand");
}

fn directory_bytes(ctx: &Ctx<'_>, root: &Path) -> u64 {
    let mut total = 0;
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        if ctx.should_stop() {
            break;
        }
        for entry in fs::read_dir(&directory).into_iter().flatten().flatten() {
            let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if is_link(&metadata) {
                continue;
            }
            if metadata.is_dir() {
                pending.push(entry.path());
            } else {
                total += metadata.len();
            }
        }
    }
    total
}

fn repositories(ctx: &mut Ctx<'_>, repos: &[PathBuf]) -> SectionResult {
    if repos.is_empty() {
        ctx.line("no git repositories found");
        return Ok(());
    }
    if !ctx.has_tool("git") {
        ctx.line(&format!(
            "git is not on PATH: {} repositories found, status not checked",
            repos.len()
        ));
        for repo in repos {
            ctx.line(&repo.display().to_string());
        }
        return Ok(());
    }
    let mut attention = 0;
    for repo in repos.iter().take(MAX_REPOS_CHECKED) {
        ctx.check()?;
        let issues = repository_issues(ctx, repo);
        if !issues.is_empty() {
            attention += 1;
        }
        ctx.line(&format!(
            "{}  {}  {}",
            if issues.is_empty() {
                "OK         "
            } else {
                "CHECK      "
            },
            repo.display(),
            issues.join("; ")
        ));
    }
    if repos.len() > MAX_REPOS_CHECKED {
        ctx.note(&format!(
            "only the first {MAX_REPOS_CHECKED} repositories were checked"
        ));
    }
    ctx.line(&format!(
        "repositories found: {}, needing attention: {attention}",
        repos.len()
    ));
    ctx.note("'ahead' counts use the last fetch; nothing was fetched");
    Ok(())
}

fn git(ctx: &mut Ctx<'_>, repo: &Path, args: &[&str]) -> Option<String> {
    let mut all = git_prefix(repo.to_str()?);
    all.extend_from_slice(args);
    let spec = CommandSpec::new("git", &all).with_timeout(std::time::Duration::from_secs(30));
    let output = ctx.run(&spec);
    output.usable().then_some(output.stdout)
}

/// The repositories searched can belong to someone else or come from an archive, and
/// their own configuration can name programs for git to run. Git's ownership check is
/// therefore left on (never `safe.directory=*`), and the one config command `status`
/// would run without a filter is switched off.
fn git_prefix(repo: &str) -> Vec<&str> {
    vec!["-c", "core.fsmonitor=false", "-C", repo]
}

fn repository_issues(ctx: &mut Ctx<'_>, repo: &Path) -> Vec<String> {
    if git(ctx, repo, &["rev-parse", "--git-dir"]).is_none() {
        return vec![
            "git would not read it (owned by another user, or damaged): check it by hand"
                .to_string(),
        ];
    }
    let mut issues = Vec::new();
    let remote = git(ctx, repo, &["remote"]).unwrap_or_default();
    let has_remote = !remote.trim().is_empty();
    if !has_remote {
        issues.push("no remote: this repository exists only here".to_string());
    }
    let format = "--format=%(refname:short)|%(upstream:short)|%(upstream:track)";
    for line in git(ctx, repo, &["for-each-ref", format, "refs/heads"])
        .unwrap_or_default()
        .lines()
    {
        let parts: Vec<&str> = line.split('|').collect();
        match parts.as_slice() {
            [branch, "", _] if has_remote => {
                issues.push(format!("branch '{branch}' has no upstream"))
            }
            [branch, _, track] if track.contains("ahead") => {
                issues.push(format!("branch '{branch}' {track}"));
            }
            _ => {}
        }
    }
    let dirty = git(ctx, repo, &["status", "--porcelain"]).map_or(0, |t| t.lines().count());
    if dirty > 0 {
        issues.push(format!("uncommitted files: {dirty}"));
    }
    let stashes = git(ctx, repo, &["stash", "list"]).map_or(0, |t| t.lines().count());
    if stashes > 0 {
        issues.push(format!("stashes: {stashes}"));
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctx::Env;
    use crate::exec::SystemRunner;
    use crate::layout::Layout;
    use crate::options::InventoryOptions;
    use homedeck_core::CancellationToken;
    use std::time::Duration;

    #[test]
    fn only_local_fixed_volumes_are_searched() {
        let fixed = vec!["C:".to_string(), "D:".to_string()];
        let w = |mount, fs| volume_wanted(Os::Windows, mount, fs, Some(&fixed));
        assert!(w("D:\\", Some("NTFS")));
        assert!(!w("E:\\", Some("exFAT")), "a USB stick is not a fixed disk");
        assert!(!w("D:\\", Some("CDFS")));
        assert!(
            !w("Z:\\", Some("NTFS")),
            "a network drive is not a fixed disk"
        );
        assert!(!volume_wanted(Os::Windows, "D:\\", Some("NTFS"), None));

        let l = |mount, fs| volume_wanted(Os::Linux, mount, fs, None);
        assert!(l("/mnt/data", Some("ext4")));
        assert!(!l("/mnt/share", Some("nfs4")));
        assert!(!l("/mnt/share", Some("CIFS")));
        assert!(!l("/media/user/usb", Some("vfat")));
        assert!(!l("/run/media/user/usb", Some("exfat")));

        let m = |mount, fs| volume_wanted(Os::Macos, mount, fs, None);
        assert!(m("/Volumes/Data", Some("apfs")));
        assert!(!m("/Volumes/share", Some("smbfs")));
    }

    #[test]
    fn git_is_never_told_to_trust_every_repository() {
        let prefix = git_prefix("/some/repo");
        assert!(!prefix.iter().any(|arg| arg.contains("safe.directory")));
        assert!(prefix.contains(&"core.fsmonitor=false"));
    }

    #[test]
    fn the_walk_finds_the_files_and_repositories_and_skips_the_result_folder() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("work").join("proj").join(".git")).unwrap();
        fs::create_dir_all(root.path().join("mail")).unwrap();
        fs::write(root.path().join("mail").join("old.PST"), "x").unwrap();
        fs::create_dir_all(root.path().join("node_modules")).unwrap();
        fs::write(root.path().join("node_modules").join("skip.kdbx"), "x").unwrap();
        let result = root.path().join("result");
        fs::create_dir_all(&result).unwrap();
        fs::write(result.join("own.kdbx"), "x").unwrap();
        fs::write(root.path().join("vault.kdbx"), "x").unwrap();

        let layout = Layout::new(result.clone());
        let options = InventoryOptions::default();
        let env = Env {
            os: Os::current(),
            elevated: false,
            runner: &SystemRunner,
            layout: &layout,
            options: &options,
        };
        let cancel = CancellationToken::new();
        let ctx = Ctx::new(&env, &cancel, Duration::from_secs(30));
        let mut found = Found::default();
        walk(&ctx, root.path(), &result, &mut found).unwrap();

        assert_eq!(found.pst.len(), 1);
        assert_eq!(found.kdbx.len(), 1, "{:?}", found.kdbx);
        assert_eq!(found.repos.len(), 1);
    }
}
