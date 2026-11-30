//! Copying user files into the result folder, bounded and without following links.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CopyOutcome {
    Copied(u64),
    Missing,
    /// A symbolic link or junction: never followed.
    Link,
    TooLarge(u64),
    BudgetExhausted,
    Failed(String),
}

/// What one section may still copy.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CopyBudget {
    pub max_file_bytes: u64,
    pub remaining: u64,
}

pub(crate) fn is_link(metadata: &fs::Metadata) -> bool {
    if metadata.file_type().is_symlink() {
        return true;
    }
    reparse_point(metadata)
}

#[cfg(windows)]
fn reparse_point(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn reparse_point(_metadata: &fs::Metadata) -> bool {
    false
}

pub(crate) fn copy_file(source: &Path, destination: &Path, budget: &mut CopyBudget) -> CopyOutcome {
    let metadata = match fs::symlink_metadata(source) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return CopyOutcome::Missing,
        Err(error) => return CopyOutcome::Failed(error.kind().to_string()),
    };
    if is_link(&metadata) {
        return CopyOutcome::Link;
    }
    if !metadata.is_file() {
        return CopyOutcome::Failed("not a regular file".to_string());
    }
    let size = metadata.len();
    if size > budget.max_file_bytes {
        return CopyOutcome::TooLarge(size);
    }
    if size > budget.remaining {
        return CopyOutcome::BudgetExhausted;
    }
    if let Some(parent) = destination.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return CopyOutcome::Failed(error.kind().to_string());
    }
    match fs::copy(source, destination) {
        Ok(bytes) => {
            budget.remaining = budget.remaining.saturating_sub(bytes);
            CopyOutcome::Copied(bytes)
        }
        Err(error) => CopyOutcome::Failed(error.kind().to_string()),
    }
}

/// Every file below `source`, skipping links, to the same relative place below
/// `destination`. Returns what happened to each file that was not simply copied, and the
/// bytes copied.
pub(crate) fn copy_tree(
    source: &Path,
    destination: &Path,
    budget: &mut CopyBudget,
    stop: &dyn Fn() -> bool,
) -> (u64, Vec<(PathBuf, CopyOutcome)>) {
    let mut copied = 0;
    let mut problems = Vec::new();
    let mut pending = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        if stop() {
            break;
        }
        let directory = source.join(&relative);
        let Ok(entries) = fs::read_dir(&directory) else {
            problems.push((directory, CopyOutcome::Failed("unreadable".to_string())));
            continue;
        };
        for entry in entries.flatten() {
            let child_relative = relative.join(entry.file_name());
            let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if is_link(&metadata) {
                problems.push((entry.path(), CopyOutcome::Link));
            } else if metadata.is_dir() {
                pending.push(child_relative);
            } else {
                let target = destination.join(&child_relative);
                match copy_file(&entry.path(), &target, budget) {
                    CopyOutcome::Copied(bytes) => copied += bytes,
                    other => problems.push((entry.path(), other)),
                }
            }
        }
    }
    (copied, problems)
}

pub(crate) fn describe(outcome: &CopyOutcome) -> String {
    match outcome {
        CopyOutcome::Copied(bytes) => format!("copied, {bytes} bytes"),
        CopyOutcome::Missing => "not found".to_string(),
        CopyOutcome::Link => "skipped: a link is never followed".to_string(),
        CopyOutcome::TooLarge(size) => format!("skipped: {size} bytes is over the size limit"),
        CopyOutcome::BudgetExhausted => {
            "skipped: this section's copy budget is used up".to_string()
        }
        CopyOutcome::Failed(why) => format!("not copied ({why}): in use or no permission"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget(max_file: u64, remaining: u64) -> CopyBudget {
        CopyBudget {
            max_file_bytes: max_file,
            remaining,
        }
    }

    #[test]
    fn a_file_over_the_limit_is_skipped_and_nothing_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("big.bin");
        fs::write(&source, vec![0u8; 100]).unwrap();
        let target = dir.path().join("out").join("big.bin");

        let outcome = copy_file(&source, &target, &mut budget(50, 1000));

        assert_eq!(outcome, CopyOutcome::TooLarge(100));
        assert!(!target.exists());
    }

    #[test]
    fn the_section_budget_runs_out() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("a.bin");
        fs::write(&source, vec![0u8; 80]).unwrap();
        let mut limits = budget(1000, 100);

        assert_eq!(
            copy_file(&source, &dir.path().join("one"), &mut limits),
            CopyOutcome::Copied(80)
        );
        assert_eq!(
            copy_file(&source, &dir.path().join("two"), &mut limits),
            CopyOutcome::BudgetExhausted
        );
    }

    #[test]
    fn a_missing_file_is_reported_not_raised() {
        let dir = tempfile::tempdir().unwrap();
        let outcome = copy_file(
            &dir.path().join("absent"),
            &dir.path().join("x"),
            &mut budget(10, 10),
        );
        assert_eq!(outcome, CopyOutcome::Missing);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_is_never_followed() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.txt");
        fs::write(&real, "secret target").unwrap();
        let link = dir.path().join("link.txt");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let target = dir.path().join("out.txt");

        let outcome = copy_file(&link, &target, &mut budget(1000, 1000));

        assert_eq!(outcome, CopyOutcome::Link);
        assert!(!target.exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_tree_copy_skips_linked_directories() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("private.txt"), "elsewhere").unwrap();
        let source = dir.path().join("src");
        fs::create_dir_all(source.join("sub")).unwrap();
        fs::write(source.join("sub").join("kept.txt"), "kept").unwrap();
        std::os::unix::fs::symlink(outside.path(), source.join("escape")).unwrap();
        let target = dir.path().join("dst");

        let (bytes, problems) = copy_tree(&source, &target, &mut budget(1000, 1000), &|| false);

        assert_eq!(bytes, 4);
        assert!(target.join("sub").join("kept.txt").is_file());
        assert!(!target.join("escape").exists());
        assert!(problems.iter().any(|(_, o)| *o == CopyOutcome::Link));
    }

    #[test]
    fn a_tree_copy_keeps_the_relative_layout() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("src");
        fs::create_dir_all(source.join("a").join("b")).unwrap();
        fs::write(source.join("a").join("b").join("f.txt"), "12345").unwrap();
        let target = dir.path().join("dst");

        let (bytes, problems) = copy_tree(&source, &target, &mut budget(1000, 1000), &|| false);

        assert_eq!(bytes, 5);
        assert!(problems.is_empty());
        assert!(target.join("a").join("b").join("f.txt").is_file());
    }
}
