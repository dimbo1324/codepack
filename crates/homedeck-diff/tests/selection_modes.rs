//! Diff selections through the public API, with repositories built by `git2` only.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use git2::{IndexAddOption, Repository, Signature};
use homedeck_core::CancellationToken;
use homedeck_diff::{
    DiffError, DiffOptions, FileStatus, Snapshot, count_loc_if_countable, hash_file,
    resolve_diff_selection, snapshot_project, uncommitted_selection, write_diff_report,
};

fn init() -> (tempfile::TempDir, Repository) {
    let dir = tempfile::tempdir().unwrap();
    let repo = Repository::init(dir.path()).unwrap();
    (dir, repo)
}

fn commit_all(repo: &Repository, message: &str) -> git2::Oid {
    let mut index = repo.index().unwrap();
    index.add_all(["*"], IndexAddOption::DEFAULT, None).unwrap();
    index.update_all(["*"], None).unwrap();
    index.write().unwrap();
    let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
    let signature = Signature::now("Test", "test@example.local").unwrap();
    let parent = repo.head().ok().and_then(|head| head.peel_to_commit().ok());
    let parents: Vec<&git2::Commit<'_>> = parent.iter().collect();
    repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        message,
        &tree,
        &parents,
    )
    .unwrap()
}

fn options(mode: &str, base: &str, target: &str) -> DiffOptions {
    DiffOptions {
        mode: mode.to_string(),
        base_ref: base.to_string(),
        target_ref: target.to_string(),
    }
}

fn resolve(
    root: &Path,
    options: &DiffOptions,
    previous: Option<&Snapshot>,
) -> homedeck_diff::DiffSelection {
    resolve_diff_selection(
        root,
        options,
        previous,
        &HashSet::new(),
        &|_: &Path| true,
        &CancellationToken::new(),
    )
    .unwrap()
}

fn status_of(selection: &homedeck_diff::DiffSelection, path: &str) -> Option<FileStatus> {
    selection
        .files
        .iter()
        .find(|file| file.relative_path == path)
        .map(|file| file.status)
}

#[test]
fn a_repository_with_no_commits_degrades_to_a_full_export_in_git_modes() {
    let (dir, _repo) = init();
    fs::write(dir.path().join("a.txt"), "x").unwrap();
    let selection = resolve(dir.path(), &options("git_ref", "HEAD", ""), None);
    assert_eq!(selection.mode, "all");
    assert!(!selection.is_limited());
    assert!(selection.warning.is_some());
}

#[test]
fn uncommitted_in_a_repository_with_no_commits_lists_untracked_files_as_added() {
    let (dir, _repo) = init();
    fs::write(dir.path().join("a.txt"), "x\n").unwrap();
    let selection = uncommitted_selection(dir.path());
    assert_eq!(selection.mode, "uncommitted");
    assert_eq!(status_of(&selection, "a.txt"), Some(FileStatus::Added));
    assert_eq!(selection.files[0].first_changed_line, Some(1));
}

#[test]
fn a_clean_working_tree_selects_nothing_but_stays_limited() {
    let (dir, repo) = init();
    fs::write(dir.path().join("a.txt"), "x\n").unwrap();
    commit_all(&repo, "init");
    let selection = uncommitted_selection(dir.path());
    assert!(selection.files.is_empty());
    assert!(selection.is_limited());
    assert!(selection.paths.unwrap().is_empty());
}

#[test]
fn unknown_references_degrade_with_a_warning_instead_of_failing() {
    let (dir, repo) = init();
    fs::write(dir.path().join("a.txt"), "x\n").unwrap();
    commit_all(&repo, "init");
    let bad_base = resolve(dir.path(), &options("git_ref", "no-such-ref", ""), None);
    assert_eq!(bad_base.mode, "all");
    assert!(bad_base.warning.is_some());
    let bad_target = resolve(dir.path(), &options("git_ref", "HEAD", "no-such-ref"), None);
    assert_eq!(bad_target.mode, "all");
    assert!(bad_target.warning.is_some());
}

#[test]
fn git_ref_selection_classifies_added_modified_deleted_and_reports_the_first_changed_line() {
    let (dir, repo) = init();
    let body: String = (1..=10).map(|n| format!("line {n}\n")).collect();
    fs::write(dir.path().join("keep.txt"), &body).unwrap();
    fs::write(dir.path().join("gone.txt"), "bye\n").unwrap();
    let base = commit_all(&repo, "base");

    fs::write(
        dir.path().join("keep.txt"),
        body.replace("line 7", "LINE SEVEN"),
    )
    .unwrap();
    fs::remove_file(dir.path().join("gone.txt")).unwrap();
    fs::write(dir.path().join("new.txt"), "fresh\n").unwrap();
    commit_all(&repo, "change");

    let selection = resolve(dir.path(), &options("git_ref", &base.to_string(), ""), None);
    assert_eq!(selection.mode, "git_ref");
    assert_eq!(
        status_of(&selection, "keep.txt"),
        Some(FileStatus::Modified)
    );
    assert_eq!(status_of(&selection, "gone.txt"), Some(FileStatus::Deleted));
    assert_eq!(status_of(&selection, "new.txt"), Some(FileStatus::Added));
    let paths = selection.paths.as_ref().unwrap();
    assert!(paths.contains("keep.txt") && paths.contains("new.txt"));
    assert!(
        !paths.contains("gone.txt"),
        "a deleted file is not a path to export"
    );
    let keep = selection
        .files
        .iter()
        .find(|f| f.relative_path == "keep.txt")
        .unwrap();
    assert_eq!(keep.first_changed_line, Some(7));
    assert_eq!(selection.deleted().count(), 1);
    let names: Vec<&str> = selection
        .files
        .iter()
        .map(|f| f.relative_path.as_str())
        .collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
}

#[test]
fn binary_files_are_selected_without_a_first_changed_line() {
    let (dir, repo) = init();
    fs::write(dir.path().join("blob.bin"), [0u8, 1, 2, 3]).unwrap();
    let base = commit_all(&repo, "base");
    fs::write(dir.path().join("blob.bin"), [0u8, 9, 9, 9, 9]).unwrap();
    commit_all(&repo, "change");
    let selection = resolve(dir.path(), &options("git_ref", &base.to_string(), ""), None);
    assert_eq!(
        status_of(&selection, "blob.bin"),
        Some(FileStatus::Modified)
    );
    assert_eq!(selection.files[0].first_changed_line, None);
}

#[test]
fn identical_base_and_head_select_nothing() {
    let (dir, repo) = init();
    fs::write(dir.path().join("a.txt"), "x\n").unwrap();
    commit_all(&repo, "init");
    let selection = resolve(dir.path(), &options("git_ref", "  HEAD  ", " "), None);
    assert_eq!(selection.base, "HEAD", "refs are trimmed");
    assert!(selection.files.is_empty());
    assert!(selection.is_limited());
}

#[test]
fn staged_deletion_and_staged_new_file_follow_the_legacy_priority() {
    let (dir, repo) = init();
    fs::write(dir.path().join("old.txt"), "x\n").unwrap();
    commit_all(&repo, "init");
    fs::remove_file(dir.path().join("old.txt")).unwrap();
    fs::write(dir.path().join("staged.txt"), "y\n").unwrap();
    let mut index = repo.index().unwrap();
    index.add_path(Path::new("staged.txt")).unwrap();
    index.write().unwrap();
    let selection = uncommitted_selection(dir.path());
    assert_eq!(status_of(&selection, "old.txt"), Some(FileStatus::Deleted));
    assert_eq!(
        status_of(&selection, "staged.txt"),
        Some(FileStatus::Modified),
        "a staged new file is not a bare `??` in legacy's parser"
    );
}

#[test]
fn nested_paths_use_backslashes_in_selections() {
    let (dir, repo) = init();
    fs::create_dir_all(dir.path().join("src/deep")).unwrap();
    fs::write(dir.path().join("src/deep/a.txt"), "x\n").unwrap();
    commit_all(&repo, "init");
    fs::write(dir.path().join("src/deep/a.txt"), "y\n").unwrap();
    let selection = uncommitted_selection(dir.path());
    assert_eq!(selection.files[0].relative_path, "src\\deep\\a.txt");
}

#[test]
fn last_export_mode_without_a_baseline_marks_everything_added() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.txt"), "one\ntwo\n").unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    fs::write(dir.path().join("sub/b.txt"), "x").unwrap();
    let selection = resolve(dir.path(), &options("last_export", "", ""), None);
    assert_eq!(selection.files.len(), 2);
    assert!(
        selection
            .files
            .iter()
            .all(|f| f.status == FileStatus::Added)
    );
    assert!(selection.warning.is_some());
}

#[test]
fn last_export_mode_sees_a_change_after_a_snapshot_and_a_deletion() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.txt"), "one\n").unwrap();
    fs::write(dir.path().join("b.txt"), "two\n").unwrap();
    let ignored = HashSet::new();
    let baseline = snapshot_project(
        dir.path(),
        &ignored,
        &|_: &Path| true,
        &CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(baseline.files.len(), 2);

    fs::write(dir.path().join("a.txt"), "one changed\n").unwrap();
    fs::remove_file(dir.path().join("b.txt")).unwrap();
    fs::write(dir.path().join("c.txt"), "three\n").unwrap();
    let selection = resolve(dir.path(), &options("last_export", "", ""), Some(&baseline));
    assert_eq!(status_of(&selection, "a.txt"), Some(FileStatus::Modified));
    assert_eq!(status_of(&selection, "b.txt"), Some(FileStatus::Deleted));
    assert_eq!(status_of(&selection, "c.txt"), Some(FileStatus::Added));

    let unchanged = resolve(
        dir.path(),
        &options("last_export", "", ""),
        Some(
            &snapshot_project(
                dir.path(),
                &ignored,
                &|_: &Path| true,
                &CancellationToken::new(),
            )
            .unwrap(),
        ),
    );
    assert!(unchanged.files.is_empty());
    assert!(unchanged.is_limited());
}

#[test]
fn snapshot_of_an_empty_directory_is_empty_and_a_cancelled_one_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let snapshot = snapshot_project(
        dir.path(),
        &HashSet::new(),
        &|_: &Path| true,
        &CancellationToken::new(),
    )
    .unwrap();
    assert!(snapshot.files.is_empty());

    fs::write(dir.path().join("a.txt"), "x").unwrap();
    let token = CancellationToken::new();
    token.cancel();
    let cancelled = snapshot_project(dir.path(), &HashSet::new(), &|_: &Path| true, &token);
    assert!(matches!(cancelled, Err(DiffError::Cancelled)));
}

#[test]
fn snapshot_counts_only_non_blank_lines_of_countable_files() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.txt"), "one\n\n  \ntwo\n").unwrap();
    fs::write(dir.path().join("b.bin"), "one\ntwo\n").unwrap();
    let snapshot = snapshot_project(
        dir.path(),
        &HashSet::new(),
        &|path: &Path| path.extension().is_some_and(|e| e == "txt"),
        &CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(snapshot.files["a.txt"].loc, 2);
    assert_eq!(snapshot.files["b.bin"].loc, 0);
    assert_eq!(snapshot.files["a.txt"].size, 12);
    assert_eq!(
        count_loc_if_countable(&dir.path().join("a.txt"), &|_: &Path| true),
        2
    );
}

#[test]
fn hashing_is_content_based_and_known_for_the_empty_file() {
    let dir = tempfile::tempdir().unwrap();
    let empty = dir.path().join("empty");
    fs::write(&empty, b"").unwrap();
    assert_eq!(
        hash_file(&empty).unwrap(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    let a = dir.path().join("a");
    let b = dir.path().join("b");
    fs::write(&a, b"same").unwrap();
    fs::write(&b, b"same").unwrap();
    assert_eq!(hash_file(&a).unwrap(), hash_file(&b).unwrap());
    fs::write(&b, b"diff").unwrap();
    assert_ne!(hash_file(&a).unwrap(), hash_file(&b).unwrap());
}

#[test]
fn the_report_truncates_long_lists_and_is_written_with_its_warning() {
    let dir = tempfile::tempdir().unwrap();
    let (repo_dir, _repo) = init();
    for index in 0..520 {
        fs::write(repo_dir.path().join(format!("f{index:03}.txt")), "x\n").unwrap();
    }
    let selection = uncommitted_selection(repo_dir.path());
    assert_eq!(selection.files.len(), 520);
    let report = dir.path().join("nested/report.md");
    write_diff_report(&report, &selection).unwrap();
    let text = fs::read_to_string(&report).unwrap();
    assert!(text.contains("f499.txt"));
    assert!(!text.contains("f519.txt"));
    assert!(text.contains("и ещё 20"));

    let blocker = dir.path().join("blocker");
    fs::write(&blocker, "file").unwrap();
    let failed = write_diff_report(&blocker.join("r.md"), &selection);
    assert!(matches!(failed, Err(DiffError::Write { .. })));
}
