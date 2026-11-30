//! Pipeline step 2 ("copy"): materializes the staged project directory from an
//! already-computed [`ExportPlan`], ported from legacy `services/copy_service.py`.
//!
//! ## Design deviation from legacy: no second, independent tree walk
//!
//! Legacy's `copy_project` performs its own `os.walk`, re-checking
//! `should_ignore_dir`/`.exportignore`/safety inline as it goes. This crate's copy step
//! instead iterates `ExportPlan.included_files` — the file list step 1
//! ([`crate::plan::run_export_plan`]) already produced via a single real directory
//! walk (`homedeck_scanner::walk_project`) — and layers only the diff-selection and
//! safety-mode filters on top (`task-checklist.md`'s S9 design decision). A real
//! directory walk therefore happens exactly once per export run, not twice.
//!
//! This has real, documented consequences for [`CopyStats`]:
//!
//! - **`symlinks_skipped` is always `0` here.** `homedeck_scanner::walk_project`
//!   already excludes symlinked entries at scan time (invariant I7) — the same safety
//!   guarantee legacy's copy step separately re-enforced now happens strictly earlier,
//!   once, not a regression.
//! - **`dirs_skipped` has no natural meaning inside a flat per-file loop** over an
//!   already-filtered list (there is no directory-level recursion left to skip
//!   *during* copying). It is populated from `export_plan.skipped_dirs.len()` instead
//!   — the count step 1 already computed, surfaced through this field rather than
//!   re-derived by a second walk.
//! - **`files_skipped_by_safety` is counted from the plan, not from this loop.** Since
//!   2026-07-25 `build_export_plan` classifies safe-mode exclusions itself (restoring
//!   legacy's own behavior), so unsafe files never reach `included_files` and the
//!   in-loop check below can no longer fire. That check is kept as defense in depth —
//!   `copy_project` is public and a caller may hand it a plan built with
//!   `no_safety_classification` — but the reported count is derived from
//!   `export_plan.excluded_files`, which is where those files now are. Reading it from
//!   the loop alone would have silently reported zero safety skips forever.
//! - The diff-skip branch increments only `files_skipped_by_diff`, matching legacy's own
//!   separate counter for that branch.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use homedeck_core::{CancellationToken, CopyStats, LogLevel};
use homedeck_scanner::ExportPlan;
use homedeck_security::should_skip_file_for_safety;

use crate::error::{EngineError, Result};
use crate::relpath::to_relative_path;

/// Gives the staged copy the source file's permission bits.
///
/// Without this every copied file lands at whatever the process umask says, so a
/// project's `gradlew`, `./configure` and shell scripts arrive in the bundle unable to
/// run. Nothing on Windows notices; on Linux it is the difference between a bundle
/// somebody can build from and one they have to repair first. The mode then travels on
/// into the archive — see `homedeck_archive`'s own `unix_mode`.
///
/// The owner's read and write bits are forced on top of whatever the source carried,
/// because later steps of this same pipeline read the staged copy back: the scanner, the
/// text dump and the archive writer all open it. A source file the running user cannot
/// read — 0400 owned by somebody else, or 0000 — would otherwise be copied successfully
/// and then break the step after this one. Every other bit, including the executable
/// ones this exists for, is the source's.
///
/// Best effort on the `chmod` itself: a destination on a filesystem with no Unix modes
/// refuses it, and failing a copy whose bytes are all correctly written would be the
/// wrong answer to that.
#[cfg(unix)]
fn preserve_mode(source: &fs::File, destination: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let mode = (source.metadata()?.permissions().mode() & 0o777) | 0o600;
    let _ = fs::set_permissions(destination, fs::Permissions::from_mode(mode));
    Ok(())
}

#[cfg(not(unix))]
fn preserve_mode(_source: &fs::File, _destination: &Path) -> std::io::Result<()> {
    Ok(())
}

/// Copies every file `export_plan` included into `project_dir`, applying the
/// diff-selection filter (`include_relative_paths`) and safety-mode filter
/// (`safe_export_mode`) on top. Never aborts on a per-file I/O error — matching
/// legacy's bare `except Exception: stats.errors += 1; continue` — except for the
/// initial creation of `project_dir` itself, which is not a per-file operation and is
/// propagated as [`EngineError::Io`].
///
/// `log` is called exactly once per candidate file, whatever the outcome (copied,
/// skipped, or errored) — mirroring legacy's per-file `log: Callable[[str], None]`
/// progress narration. A future orchestrator adapts a real progress-channel sender
/// into this callback shape, the same way it will for every other pipeline step.
///
/// The level each call passes matters (audit 2026-09-07, G-1): a per-file "copied: …"
/// line is `Debug` — at fifty thousand files that is the single largest source of
/// volume the eventual log file has, and it is off by default — while a skip carries
/// its own reason at `Warn` and an actual failure is `Error`. Before this, every line
/// here was the same severity; now the level is what a log file (or any other consumer
/// that decides what to keep) can filter on.
pub fn copy_project(
    export_plan: &ExportPlan,
    include_relative_paths: Option<&HashSet<String>>,
    safe_export_mode: &str,
    source_root: &Path,
    project_dir: &Path,
    cancel: &CancellationToken,
    log: &dyn Fn(LogLevel, &str),
) -> Result<CopyStats> {
    fs::create_dir_all(project_dir).map_err(|source| EngineError::Io {
        path: project_dir.to_path_buf(),
        source,
    })?;

    // Files step 1 excluded for safety reasons. An entry counts only when the recorded
    // reason is the one the safety policy itself produced — a file excluded by an
    // `.exportignore` rule that also happens to be unsafe was skipped by the rule, and
    // legacy would not have counted it here either.
    let skipped_by_safety = export_plan
        .excluded_files
        .iter()
        .filter(|planned| {
            let decision = should_skip_file_for_safety(
                &to_relative_path(&planned.relative_path),
                safe_export_mode,
            );
            decision.skip && decision.reason == planned.reason
        })
        .count();

    let mut stats = CopyStats {
        dirs_created: 1,
        dirs_skipped: u32::try_from(export_plan.skipped_dirs.len()).unwrap_or(u32::MAX),
        files_skipped: u32::try_from(skipped_by_safety).unwrap_or(u32::MAX),
        files_skipped_by_safety: u32::try_from(skipped_by_safety).unwrap_or(u32::MAX),
        ..CopyStats::default()
    };
    let mut created_dirs: HashSet<PathBuf> = HashSet::new();
    created_dirs.insert(project_dir.to_path_buf());

    for planned in &export_plan.included_files {
        if cancel.is_cancelled() {
            break;
        }

        if let Some(selected) = include_relative_paths
            && !selected.contains(&planned.relative_path)
        {
            stats.files_skipped_by_diff += 1;
            log(
                LogLevel::Debug,
                &format!("skipped (not in diff selection): {}", planned.relative_path),
            );
            continue;
        }

        let relative = to_relative_path(&planned.relative_path);
        let decision = should_skip_file_for_safety(&relative, safe_export_mode);
        if decision.skip {
            stats.files_skipped += 1;
            stats.files_skipped_by_safety += 1;
            log(
                LogLevel::Warn,
                &format!(
                    "skipped by safety mode: {} ({})",
                    planned.relative_path, decision.reason
                ),
            );
            continue;
        }

        let source_path = source_root.join(&relative);
        let dest_path = project_dir.join(&relative);

        let Some(parent) = dest_path.parent() else {
            stats.errors += 1;
            log(
                LogLevel::Error,
                &format!(
                    "cannot determine parent directory for {}",
                    planned.relative_path
                ),
            );
            continue;
        };

        if !created_dirs.contains(parent) {
            match fs::create_dir_all(parent) {
                Ok(()) => {
                    created_dirs.insert(parent.to_path_buf());
                    stats.dirs_created += 1;
                }
                Err(source) => {
                    stats.errors += 1;
                    log(
                        LogLevel::Error,
                        &format!("cannot create directory {}: {source}", parent.display()),
                    );
                    continue;
                }
            }
        }

        match copy_regular_file(&source_path, &dest_path, cancel) {
            Ok(()) => {
                stats.files_copied += 1;
                log(
                    LogLevel::Debug,
                    &format!("copied: {}", planned.relative_path),
                );
            }
            Err(_) if cancel.is_cancelled() => break,
            Err(source) => {
                stats.errors += 1;
                log(
                    LogLevel::Error,
                    &format!("cannot copy {}: {source}", planned.relative_path),
                );
            }
        }
    }

    Ok(stats)
}

/// Copies `source` to `destination`, refusing anything that is not a regular file.
///
/// `walk_project` already excludes symlinks, but time passes between the walk and the
/// copy, and `fs::copy` follows a link — so a path that was a file when it was planned
/// and is a link when it is copied puts the link's target into the bundle, possibly from
/// outside the project. That is invariant I7 defeated by a window rather than by a
/// mistake (audit No. 31).
///
/// ## What this closes, and what it does not
///
/// Two layers. The `symlink_metadata` pre-check refuses a symlink standing where a file
/// was planned, with a clear reason. The open itself then does not follow a link either:
/// `O_NOFOLLOW` on Unix, and on Windows `FILE_FLAG_OPEN_REPARSE_POINT` followed by a
/// check of the *open handle*, which reports the link rather than its target. A path
/// swapped for a link between the pre-check and the open is therefore refused, not read.
///
/// Not covered: a parent directory swapped for a link. Both flags apply to the last path
/// component only, so a link placed on a directory above the file is still resolved by
/// the operating system.
fn copy_regular_file(
    source: &Path,
    destination: &Path,
    cancel: &CancellationToken,
) -> std::io::Result<()> {
    // `symlink_metadata` is the one that does **not** follow a link, so this is what
    // actually answers "is the thing at this path a symlink". Kept first for the clear
    // message; the open below is what holds the line if the path changes after it.
    if fs::symlink_metadata(source)?.file_type().is_symlink() {
        return Err(refused_symlink());
    }

    let mut input = open_without_following(source)?;
    // Kept, and not redundant: it catches what the path check cannot — a directory, a
    // FIFO, a device — and it is the one check made against the thing actually opened.
    if !input.metadata()?.file_type().is_file() {
        return Err(std::io::Error::other(
            "not a regular file when it came to be copied; a special file appeared where the plan saw an ordinary file",
        ));
    }

    let mut output = fs::File::create(destination)?;
    copy_unless_cancelled(&mut input, &mut output, cancel)?;
    // After the bytes: a read-only mode set first would stop the write that follows it.
    preserve_mode(&input, destination)
}

/// `io::copy` with the cancellation token asked between chunks, so cancelling is noticed
/// inside one very large file and not only between files. The half-written copy is left
/// to the pipeline's staging cleanup.
fn copy_unless_cancelled(
    input: &mut impl std::io::Read,
    output: &mut impl std::io::Write,
    cancel: &CancellationToken,
) -> std::io::Result<()> {
    let mut chunk = vec![0u8; 256 * 1024];
    loop {
        if cancel.is_cancelled() {
            return Err(std::io::Error::other("cancelled while copying"));
        }
        match input.read(&mut chunk) {
            Ok(0) => return Ok(()),
            Ok(read) => output.write_all(&chunk[..read])?,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}

fn refused_symlink() -> std::io::Error {
    std::io::Error::other(
        "not a regular file when it came to be copied; a symlink appeared where the plan saw an ordinary file",
    )
}

#[cfg(unix)]
fn open_without_following(path: &Path) -> std::io::Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;

    fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .map_err(|error| {
            if error.raw_os_error() == Some(libc::ELOOP) {
                refused_symlink()
            } else {
                error
            }
        })
}

#[cfg(windows)]
fn open_without_following(path: &Path) -> std::io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;

    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    // With the flag above a link is opened as itself, and the handle's own metadata says
    // so (std reads the reparse tag, so a symlink or a junction is `is_symlink`, while
    // other reparse points such as cloud placeholders stay ordinary files).
    if file.metadata()?.file_type().is_symlink() {
        return Err(refused_symlink());
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use homedeck_scanner::{ExportIgnoreRules, ScanOptions, build_export_plan};
    use std::sync::Mutex;

    fn no_log(_: LogLevel, _: &str) {}

    fn plan_for(source_root: &Path) -> ExportPlan {
        let options = ScanOptions::default();
        let rules = ExportIgnoreRules::from_project_and_config(source_root, &options);
        build_export_plan(
            source_root,
            &options,
            &rules,
            &homedeck_scanner::no_safety_classification,
            &CancellationToken::new(),
        )
        .unwrap()
    }

    #[test]
    fn a_copy_stops_between_chunks_once_cancelled() {
        let cancel = CancellationToken::new();
        let data = vec![1u8; 1_000_000];
        let mut copied = Vec::new();
        copy_unless_cancelled(&mut &data[..], &mut copied, &cancel).unwrap();
        assert_eq!(copied, data);

        cancel.cancel();
        let mut stopped = Vec::new();
        assert!(copy_unless_cancelled(&mut &data[..], &mut stopped, &cancel).is_err());
        assert!(stopped.is_empty());
    }

    #[test]
    fn copies_every_included_file_preserving_the_tree() {
        let source = tempfile::tempdir().unwrap();
        fs::create_dir_all(source.path().join("src")).unwrap();
        fs::write(source.path().join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(source.path().join("README.md"), "hello").unwrap();

        let plan = plan_for(source.path());
        let dest = tempfile::tempdir().unwrap();
        let project_dir = dest.path().join("project");

        let stats = copy_project(
            &plan,
            None,
            "full",
            source.path(),
            &project_dir,
            &CancellationToken::new(),
            &no_log,
        )
        .unwrap();

        assert_eq!(stats.files_copied, 2);
        assert_eq!(stats.errors, 0);
        assert!(project_dir.join("src/main.rs").is_file());
        assert!(project_dir.join("README.md").is_file());
    }

    #[test]
    fn symlinks_skipped_is_always_zero_since_the_plan_already_excluded_them() {
        let source = tempfile::tempdir().unwrap();
        fs::write(source.path().join("main.py"), "x").unwrap();
        let plan = plan_for(source.path());
        let dest = tempfile::tempdir().unwrap();

        let stats = copy_project(
            &plan,
            None,
            "full",
            source.path(),
            &dest.path().join("project"),
            &CancellationToken::new(),
            &no_log,
        )
        .unwrap();

        assert_eq!(stats.symlinks_skipped, 0);
    }

    #[test]
    fn dirs_skipped_surfaces_the_plans_own_skipped_dir_count() {
        let source = tempfile::tempdir().unwrap();
        fs::write(source.path().join("main.py"), "x").unwrap();
        fs::create_dir_all(source.path().join("node_modules")).unwrap();
        fs::write(source.path().join("node_modules/pkg.js"), "x").unwrap();
        let plan = plan_for(source.path());
        assert_eq!(plan.skipped_dirs.len(), 1);
        let dest = tempfile::tempdir().unwrap();

        let stats = copy_project(
            &plan,
            None,
            "full",
            source.path(),
            &dest.path().join("project"),
            &CancellationToken::new(),
            &no_log,
        )
        .unwrap();

        assert_eq!(stats.dirs_skipped, 1);
    }

    #[test]
    fn safety_mode_skip_increments_both_files_skipped_and_files_skipped_by_safety() {
        let source = tempfile::tempdir().unwrap();
        fs::write(source.path().join("main.py"), "x").unwrap();
        fs::write(source.path().join(".env"), "SECRET=1").unwrap();
        let plan = plan_for(source.path());
        let dest = tempfile::tempdir().unwrap();

        let stats = copy_project(
            &plan,
            None,
            "safe",
            source.path(),
            &dest.path().join("project"),
            &CancellationToken::new(),
            &no_log,
        )
        .unwrap();

        assert_eq!(stats.files_copied, 1);
        assert_eq!(stats.files_skipped, 1);
        assert_eq!(stats.files_skipped_by_safety, 1);
        assert!(!dest.path().join("project/.env").exists());
    }

    #[test]
    fn diff_skip_increments_only_files_skipped_by_diff_not_files_skipped() {
        let source = tempfile::tempdir().unwrap();
        fs::write(source.path().join("main.py"), "x").unwrap();
        fs::write(source.path().join("other.py"), "y").unwrap();
        let plan = plan_for(source.path());
        let dest = tempfile::tempdir().unwrap();

        let mut selected = HashSet::new();
        selected.insert("main.py".to_string());

        let stats = copy_project(
            &plan,
            Some(&selected),
            "full",
            source.path(),
            &dest.path().join("project"),
            &CancellationToken::new(),
            &no_log,
        )
        .unwrap();

        assert_eq!(stats.files_copied, 1);
        assert_eq!(stats.files_skipped_by_diff, 1);
        assert_eq!(stats.files_skipped, 0);
    }

    #[test]
    fn cancellation_mid_loop_yields_a_partial_but_error_free_result() {
        let source = tempfile::tempdir().unwrap();
        for i in 0..20 {
            fs::write(source.path().join(format!("file{i:02}.py")), "x").unwrap();
        }
        let plan = plan_for(source.path());
        assert_eq!(plan.included_files.len(), 20);
        let dest = tempfile::tempdir().unwrap();
        let cancel = CancellationToken::new();

        // Cancel the token from a controlled point rather than a real-time race:
        // `log` fires exactly once per processed file, so flipping the token on its
        // 5th call cancels after 5 files and lets the next loop iteration's
        // `cancel.is_cancelled()` check stop the copy.
        let cancel_for_log = cancel.clone();
        let processed = Mutex::new(0u32);
        let log = move |_: LogLevel, _: &str| {
            let mut count = processed.lock().unwrap();
            *count += 1;
            if *count == 5 {
                cancel_for_log.cancel();
            }
        };

        let stats = copy_project(
            &plan,
            None,
            "full",
            source.path(),
            &dest.path().join("project"),
            &cancel,
            &log,
        )
        .unwrap();

        assert_eq!(stats.errors, 0);
        assert!(
            stats.files_copied >= 5,
            "files_copied = {}",
            stats.files_copied
        );
        assert!(
            stats.files_copied < 20,
            "files_copied = {}",
            stats.files_copied
        );
    }

    #[test]
    fn a_file_that_vanished_after_planning_is_one_error_and_the_rest_still_copy() {
        let source = tempfile::tempdir().unwrap();
        fs::write(source.path().join("a.py"), "a").unwrap();
        fs::write(source.path().join("b.py"), "b").unwrap();
        let plan = plan_for(source.path());
        fs::remove_file(source.path().join("a.py")).unwrap();
        let dest = tempfile::tempdir().unwrap();
        let messages = Mutex::new(Vec::new());
        let log = |level: LogLevel, message: &str| {
            messages.lock().unwrap().push((level, message.to_string()));
        };

        let stats = copy_project(
            &plan,
            None,
            "full",
            source.path(),
            &dest.path().join("project"),
            &CancellationToken::new(),
            &log,
        )
        .unwrap();

        assert_eq!(stats.errors, 1);
        assert_eq!(stats.files_copied, 1);
        assert!(dest.path().join("project/b.py").is_file());
        assert!(!dest.path().join("project/a.py").exists());
        let messages = messages.lock().unwrap();
        assert!(
            messages
                .iter()
                .any(|(level, text)| *level == LogLevel::Error && text.contains("a.py")),
            "{messages:?}"
        );
    }

    #[test]
    fn a_destination_directory_that_cannot_be_created_costs_only_its_own_files() {
        let source = tempfile::tempdir().unwrap();
        fs::create_dir_all(source.path().join("blocked")).unwrap();
        fs::write(source.path().join("blocked/x.py"), "x").unwrap();
        fs::write(source.path().join("ok.py"), "ok").unwrap();
        let plan = plan_for(source.path());
        let dest = tempfile::tempdir().unwrap();
        let project_dir = dest.path().join("project");
        fs::create_dir_all(&project_dir).unwrap();
        fs::write(
            project_dir.join("blocked"),
            "a file where a folder is needed",
        )
        .unwrap();

        let stats = copy_project(
            &plan,
            None,
            "full",
            source.path(),
            &project_dir,
            &CancellationToken::new(),
            &no_log,
        )
        .unwrap();

        assert_eq!(stats.errors, 1);
        assert_eq!(stats.files_copied, 1);
        assert!(project_dir.join("ok.py").is_file());
    }

    #[test]
    fn a_token_cancelled_before_the_loop_copies_nothing() {
        let source = tempfile::tempdir().unwrap();
        fs::write(source.path().join("a.py"), "a").unwrap();
        let plan = plan_for(source.path());
        let dest = tempfile::tempdir().unwrap();
        let cancel = CancellationToken::new();
        cancel.cancel();

        let stats = copy_project(
            &plan,
            None,
            "full",
            source.path(),
            &dest.path().join("project"),
            &cancel,
            &no_log,
        )
        .unwrap();

        assert_eq!(stats.files_copied, 0);
        assert_eq!(stats.errors, 0);
    }
}

#[cfg(test)]
mod descriptor_tests {
    use super::*;

    /// An ordinary file copies, byte for byte.
    #[test]
    fn a_regular_file_copies_its_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("a.txt");
        let destination = dir.path().join("b.txt");
        fs::write(&source, b"hello\n").unwrap();

        copy_regular_file(&source, &destination, &CancellationToken::new())
            .expect("an ordinary file copies");
        assert_eq!(fs::read(&destination).unwrap(), b"hello\n");
    }

    /// A directory is not a regular file, and the refusal names why rather than producing
    /// a confusing I/O error further along.
    #[test]
    fn a_directory_is_refused_by_the_descriptor_check() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("sub");
        fs::create_dir_all(&source).unwrap();

        let error = copy_regular_file(&source, &dir.path().join("out"), &CancellationToken::new())
            .expect_err("a directory is not a file to copy");
        // On some platforms opening a directory fails outright; on others the descriptor
        // check is what refuses it. Either is correct — what matters is that it is
        // refused rather than copied.
        let rendered = error.to_string();
        assert!(!rendered.is_empty(), "{rendered}");
    }

    /// The same case on Windows, where creating a symlink needs Developer Mode or an
    /// elevated shell. When it cannot be created the test says so and stops rather than
    /// passing quietly — a skip that looks like a pass is how the Unix version of this
    /// went unrun for weeks.
    #[cfg(windows)]
    #[test]
    fn a_symlink_that_appeared_after_planning_is_refused_rather_than_followed_on_windows() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside-the-project.txt");
        fs::write(
            &outside,
            b"a secret from beyond the project
",
        )
        .unwrap();

        let planned = dir.path().join("looks-like-a-file.txt");
        if std::os::windows::fs::symlink_file(&outside, &planned).is_err() {
            eprintln!(
                "skipped: this Windows host cannot create symlinks (Developer Mode off).                  The Unix test covers the same guard."
            );
            return;
        }
        let destination = dir.path().join("copied.txt");

        let error = copy_regular_file(&planned, &destination, &CancellationToken::new())
            .expect_err("a symlink must not be copied through");
        assert!(error.to_string().contains("symlink"), "{error}");
        assert!(
            !destination.exists(),
            "the link target's bytes must not reach the bundle"
        );
    }

    /// The open itself, called directly, so the pre-check cannot be what refuses it: this
    /// is the swap-after-the-check case that `O_NOFOLLOW` exists for.
    #[cfg(unix)]
    #[test]
    fn opening_a_symlink_directly_is_refused_by_the_open_itself() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.txt");
        fs::write(&outside, b"beyond the project").unwrap();
        let link = dir.path().join("link.txt");
        std::os::unix::fs::symlink(&outside, &link).unwrap();

        let error = open_without_following(&link).expect_err("a link must not be opened");
        assert!(error.to_string().contains("symlink"), "{error}");
        assert!(open_without_following(&outside).is_ok());
    }

    #[cfg(windows)]
    #[test]
    fn opening_a_symlink_directly_is_refused_by_the_handle_check_on_windows() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.txt");
        fs::write(&outside, b"beyond the project").unwrap();
        let link = dir.path().join("link.txt");
        if std::os::windows::fs::symlink_file(&outside, &link).is_err() {
            eprintln!("skipped: this Windows host cannot create symlinks (Developer Mode off).");
            return;
        }

        let error = open_without_following(&link).expect_err("a link must not be opened");
        assert!(error.to_string().contains("symlink"), "{error}");
        assert!(open_without_following(&outside).is_ok());
    }

    /// Audit No. 31, the case that motivated the change: a symlink standing where the plan
    /// saw a file must not put its target's bytes into the bundle. `fs::copy` follows the
    /// link and would have.
    ///
    /// Unix only, because that is where a test can create a symlink without elevation;
    /// the guard itself is platform-independent, and `#[cfg(unix)]` test helpers are kept
    /// in this project for exactly this reason (`15-command-reference.md`).
    #[cfg(unix)]
    #[test]
    fn a_symlink_that_appeared_after_planning_is_refused_rather_than_followed() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside-the-project.txt");
        fs::write(&outside, b"a secret from beyond the project\n").unwrap();

        let planned = dir.path().join("looks-like-a-file.txt");
        std::os::unix::fs::symlink(&outside, &planned).unwrap();
        let destination = dir.path().join("copied.txt");

        let error = copy_regular_file(&planned, &destination, &CancellationToken::new())
            .expect_err("a symlink must not be copied through");
        assert!(error.to_string().contains("not a regular file"), "{error}");
        assert!(
            !destination.exists() || fs::read(&destination).unwrap().is_empty(),
            "the link target's bytes must not reach the bundle"
        );
    }

    /// The start of the chain: if the executable bit is lost here, there is nothing for
    /// the archive to record and nothing for an extraction to restore.
    #[cfg(unix)]
    #[test]
    fn an_executable_source_file_is_copied_as_an_executable_one() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("gradlew");
        fs::write(&source, b"#!/bin/sh\nexec gradle \"$@\"\n").unwrap();
        fs::set_permissions(&source, fs::Permissions::from_mode(0o755)).unwrap();

        let destination = dir.path().join("staged-gradlew");
        copy_regular_file(&source, &destination, &CancellationToken::new())
            .expect("an ordinary file copies");

        let mode = fs::metadata(&destination).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755, "copied as {mode:o}");
    }

    /// And an ordinary file is not quietly made executable on the way.
    #[cfg(unix)]
    #[test]
    fn a_plain_source_file_does_not_gain_the_executable_bit() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("README.md");
        fs::write(&source, b"# hello\n").unwrap();
        fs::set_permissions(&source, fs::Permissions::from_mode(0o644)).unwrap();

        let destination = dir.path().join("staged-README.md");
        copy_regular_file(&source, &destination, &CancellationToken::new())
            .expect("an ordinary file copies");

        let mode = fs::metadata(&destination).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o644, "copied as {mode:o}");
    }

    /// A source the running user cannot read is copied — the walk found it, so this
    /// process can — and the staged copy stays readable, because the scanner, the text
    /// dump and the archive writer all open it again after this step.
    #[cfg(unix)]
    #[test]
    fn a_staged_copy_is_always_readable_by_the_process_that_wrote_it() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("locked.txt");
        fs::write(&source, b"content\n").unwrap();
        fs::set_permissions(&source, fs::Permissions::from_mode(0o000)).unwrap();
        // Readable again only long enough to copy it: the point is the destination mode.
        fs::set_permissions(&source, fs::Permissions::from_mode(0o400)).unwrap();

        let destination = dir.path().join("staged-locked.txt");
        copy_regular_file(&source, &destination, &CancellationToken::new())
            .expect("a readable file copies");

        let mode = fs::metadata(&destination).unwrap().permissions().mode() & 0o777;
        assert_eq!(
            mode, 0o600,
            "staged as {mode:o}, which a later step cannot write"
        );
        assert!(fs::read(&destination).is_ok());
    }
}
