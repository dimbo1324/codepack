//! Run-directory housekeeping for the gate report: the `latest/` copy, rotation of old
//! runs, `$GITHUB_STEP_SUMMARY` and the summary's commit label.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::KEPT_RUNS;

pub(super) fn append_to_file(path: &str, content: &str) -> Result<(), String> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| format!("cannot open {path}: {error}"))?;
    file.write_all(b"```\n")
        .and_then(|_| file.write_all(content.as_bytes()))
        .and_then(|_| file.write_all(b"```\n"))
        .map_err(|error| format!("cannot write {path}: {error}"))
}

/// Copies `run_dir`'s contents into `root/target/gate-logs/latest/`, replacing whatever
/// was there — the plain-copy substitute for a symlink explained in the module doc.
pub(super) fn refresh_latest(root: &Path, run_dir: &Path) -> Result<(), String> {
    let latest = root.join("target/gate-logs/latest");
    if latest.is_dir() {
        std::fs::remove_dir_all(&latest)
            .map_err(|error| format!("cannot clear {}: {error}", latest.display()))?;
    }
    std::fs::create_dir_all(&latest)
        .map_err(|error| format!("cannot create {}: {error}", latest.display()))?;
    for entry in std::fs::read_dir(run_dir)
        .map_err(|error| format!("cannot list {}: {error}", run_dir.display()))?
        .flatten()
    {
        let path = entry.path();
        if path.is_file() {
            let target = latest.join(entry.file_name());
            std::fs::copy(&path, &target)
                .map_err(|error| format!("cannot copy {}: {error}", path.display()))?;
        }
    }
    Ok(())
}

/// Deletes every timestamped run directory under `target/gate-logs/` past [`KEPT_RUNS`],
/// oldest first by name — the timestamped directory name already sorts chronologically.
pub(super) fn rotate_old_runs(root: &Path) -> Result<(), String> {
    let gate_logs = root.join("target/gate-logs");
    let mut runs: Vec<PathBuf> = std::fs::read_dir(&gate_logs)
        .map_err(|error| format!("cannot list {}: {error}", gate_logs.display()))?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && path.file_name() != Some("latest".as_ref()))
        .collect();
    runs.sort();
    if runs.len() > KEPT_RUNS {
        for stale in &runs[..runs.len() - KEPT_RUNS] {
            std::fs::remove_dir_all(stale)
                .map_err(|error| format!("cannot remove {}: {error}", stale.display()))?;
        }
    }
    Ok(())
}

/// The gate report's own commit label: the short hash `crate::git_head_commit` resolves,
/// with `(dirty)` appended when the tree has uncommitted changes — the one thing a
/// packaging artifact's own commit label (`installer.rs`) does not need to say.
pub(super) fn git_head_commit(root: &Path) -> String {
    let commit = crate::git_head_commit(root);

    let dirty = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(root)
        .output()
        .ok()
        .map(|output| !output.stdout.is_empty())
        .unwrap_or(false);

    if dirty {
        format!("{commit} (dirty)")
    } else {
        commit
    }
}
