use std::collections::HashMap;
use std::fs;

use homedeck_core::config::Config;
use homedeck_core::{CancellationToken, progress_channel};

use super::*;

struct Fixture {
    project: tempfile::TempDir,
    out: tempfile::TempDir,
    _db: tempfile::TempDir,
    conn: Connection,
}

impl Fixture {
    fn new() -> Self {
        let project = tempfile::tempdir().unwrap();
        let db = tempfile::tempdir().unwrap();
        let conn = homedeck_storage::open(&db.path().join("history.db")).unwrap();
        Self {
            project,
            out: tempfile::tempdir().unwrap(),
            _db: db,
            conn,
        }
    }

    fn write(&self, name: &str, content: &str) {
        let path = self.project.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    /// A real pipeline run, so the snapshots compared are the ones an export records.
    fn export(&mut self, cancel: &CancellationToken) -> i64 {
        let (sender, _receiver) = progress_channel();
        crate::run_export(
            &mut self.conn,
            self.project.path(),
            self.out.path(),
            &Config::default(),
            &HashMap::new(),
            &sender,
            cancel,
        )
        .unwrap()
        .run_id
    }
}

fn added(paths: &[(&str, u64)]) -> Vec<ComparedFile> {
    paths
        .iter()
        .map(|(path, size_bytes)| ComparedFile {
            path: (*path).to_string(),
            size_bytes: *size_bytes,
        })
        .collect()
}

#[test]
fn two_runs_are_compared_by_content_in_path_order() {
    let mut fixture = Fixture::new();
    fixture.write("src/keep.rs", "same");
    fixture.write("src/change.rs", "v1");
    fixture.write("old/b.txt", "bb");
    fixture.write("old/A.txt", "a");
    let base = fixture.export(&CancellationToken::new());

    fs::remove_dir_all(fixture.project.path().join("old")).unwrap();
    fixture.write("src/change.rs", "version two");
    fixture.write("src/keep.rs", "same");
    fixture.write("new/Zed.txt", "zz");
    fixture.write("new/apple.txt", "apple");
    let target = fixture.export(&CancellationToken::new());

    let comparison = compare_export_runs(&fixture.conn, base, target).unwrap();

    assert_eq!(
        comparison.added,
        added(&[("new/apple.txt", 5), ("new/Zed.txt", 2)])
    );
    assert_eq!(
        comparison.removed,
        added(&[("old/A.txt", 1), ("old/b.txt", 2)])
    );
    assert_eq!(
        comparison.modified,
        [ModifiedFile {
            path: "src/change.rs".to_string(),
            old_size_bytes: 2,
            new_size_bytes: 11,
        }]
    );
    assert_eq!(comparison.unchanged_count, 1);

    let reversed = compare_export_runs(&fixture.conn, target, base).unwrap();
    assert_eq!(reversed.added, comparison.removed);
    assert_eq!(reversed.removed, comparison.added);

    let itself = compare_export_runs(&fixture.conn, base, base).unwrap();
    assert!(itself.added.is_empty() && itself.removed.is_empty() && itself.modified.is_empty());
    assert_eq!(itself.unchanged_count, 4);
}

#[test]
fn an_unknown_run_a_run_without_a_snapshot_and_a_foreign_run_are_named() {
    let mut fixture = Fixture::new();
    fixture.write("a.txt", "a");
    let good = fixture.export(&CancellationToken::new());
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    let without_snapshot = fixture.export(&cancelled);
    let other_project = tempfile::tempdir().unwrap();
    fs::write(other_project.path().join("b.txt"), "b").unwrap();
    fixture.project = other_project;
    let foreign = fixture.export(&CancellationToken::new());

    let unknown = compare_export_runs(&fixture.conn, good, 4096).unwrap_err();
    assert!(
        matches!(unknown, EngineError::RunNotFound { run_id: 4096 }),
        "{unknown:?}"
    );
    let missing = compare_export_runs(&fixture.conn, without_snapshot, good).unwrap_err();
    assert!(
        matches!(missing, EngineError::RunWithoutSnapshot { run_id } if run_id == without_snapshot),
        "{missing:?}"
    );
    let different = compare_export_runs(&fixture.conn, good, foreign).unwrap_err();
    assert!(
        matches!(different, EngineError::RunsFromDifferentProjects { .. }),
        "{different:?}"
    );
}

#[test]
fn the_baseline_is_the_latest_successful_run_of_that_project() {
    let mut fixture = Fixture::new();
    let root = fixture.project.path().to_path_buf();
    assert!(load_last_snapshot(&fixture.conn, &root).unwrap().is_none());

    fixture.write("a.txt", "one");
    fixture.export(&CancellationToken::new());
    fixture.write("b.txt", "two");
    fixture.export(&CancellationToken::new());
    fixture.write("c.txt", "three");
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    fixture.export(&cancelled);

    let baseline = load_last_snapshot(&fixture.conn, &root).unwrap().unwrap();
    let mut files: Vec<&str> = baseline.files.keys().map(String::as_str).collect();
    files.sort_unstable();
    assert_eq!(files, ["a.txt", "b.txt"]);
}

#[test]
fn a_project_is_recorded_under_its_history_key() {
    let mut fixture = Fixture::new();
    fixture.write("a.txt", "one");
    fixture.export(&CancellationToken::new());

    let root = fixture.project.path();
    let key = homedeck_core::history_key(root);
    assert_eq!(find_project_ids(&fixture.conn, &[key]).unwrap().len(), 1);
    assert_eq!(project_ids_for_root(&fixture.conn, root).unwrap().len(), 1);
}

#[test]
fn a_row_recorded_under_the_verbatim_spelling_is_found_from_the_plain_one() {
    let fixture = Fixture::new();
    let plain = r"C:\work\app".to_string();
    let verbatim = r"\\?\C:\work\app".to_string();
    let old_row =
        homedeck_storage::find_or_create_project(&fixture.conn, &verbatim, "app", None).unwrap();
    assert_eq!(
        find_project_ids(&fixture.conn, &[plain, verbatim]).unwrap(),
        vec![old_row]
    );
}

#[cfg(windows)]
#[test]
fn history_is_found_from_either_windows_spelling() {
    let mut fixture = Fixture::new();
    fixture.write("a.txt", "one");
    let run = fixture.export(&CancellationToken::new());

    let root = fixture.project.path().to_path_buf();
    let key = homedeck_core::history_key(&root);
    assert!(!key.starts_with(r"\\?\"), "{key}");
    let verbatim = std::path::PathBuf::from(format!(r"\\?\{key}"));
    let plain = std::path::PathBuf::from(&key);

    for spelling in [&plain, &verbatim] {
        assert!(
            load_last_snapshot(&fixture.conn, spelling)
                .unwrap()
                .is_some()
        );
        let runs = list_runs_for_root(&fixture.conn, spelling, 10).unwrap();
        assert_eq!(runs.iter().map(|r| r.id).collect::<Vec<_>>(), vec![run]);
    }
}
