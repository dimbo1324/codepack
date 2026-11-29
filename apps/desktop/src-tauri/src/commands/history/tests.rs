use std::collections::HashMap;
use std::path::{Path, PathBuf};

use codepack_core::config::Config;
use codepack_core::{CancellationToken, progress_channel};

use super::*;
use crate::commands::export::run_to_completion;

/// A real export of `root` into `database`, returning its run id.
fn export(database: &mut Connection, root: &Path, out: &Path) -> i64 {
    let config = Config {
        export_profile: "quick".to_string(),
        ..Config::default()
    };
    let (sender, receiver) = progress_channel();
    let report = run_to_completion(
        database,
        root,
        out,
        &config,
        &HashMap::new(),
        &sender,
        &CancellationToken::new(),
    )
    .unwrap();
    drop(receiver);
    assert!(report.successful, "{report:?}");
    report.run_id
}

fn project(files: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    for (name, content) in files {
        std::fs::write(dir.path().join(name), content).unwrap();
    }
    let root = resolve_project_root(&dir.path().display().to_string()).unwrap();
    (dir, root)
}

fn database() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let connection = codepack_storage::open(&dir.path().join("history.db")).unwrap();
    (dir, connection)
}

#[test]
fn history_rows_carry_the_contract_fields() {
    let (_data, mut connection) = database();
    let (_source, root) = project(&[("a.txt", "one\n")]);
    let out = tempfile::tempdir().unwrap();
    let id = export(&mut connection, &root, out.path());

    let history = fetch_history_from(&connection, Some(&root.display().to_string()), None).unwrap();
    let json = serde_json::to_value(&history).unwrap();
    let row = &json["runs"][0];
    assert_eq!(row["id"], id);
    assert_eq!(row["produced_snapshot"], true);
    assert_eq!(row["successful"], true);
    let mut keys: Vec<&String> = row.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "bytes_total",
            "cancelled",
            "diff_mode",
            "files_copied",
            "id",
            "produced_snapshot",
            "profile",
            "project_name",
            "project_root",
            "redacted_count",
            "result_path",
            "safe_mode",
            "started_at",
            "started_at_utc",
            "successful",
            "tokens_est",
        ]
    );
}

#[test]
fn two_runs_of_one_project_are_compared_file_by_file() {
    let (_data, mut connection) = database();
    let (_source, root) = project(&[
        ("kept.txt", "same\n"),
        ("changed.txt", "before\n"),
        ("removed.txt", "gone soon\n"),
    ]);
    let first_out = tempfile::tempdir().unwrap();
    let base = export(&mut connection, &root, first_out.path());

    std::fs::write(root.join("changed.txt"), "after, and longer\n").unwrap();
    std::fs::remove_file(root.join("removed.txt")).unwrap();
    std::fs::write(root.join("added.txt"), "new\n").unwrap();
    let second_out = tempfile::tempdir().unwrap();
    let target = export(&mut connection, &root, second_out.path());

    let comparison = compare_export_runs_from(&connection, base, target).unwrap();
    let json = serde_json::to_value(&comparison).unwrap();
    assert_eq!(
        json["added"],
        serde_json::json!([{ "path": "added.txt", "size_bytes": 4 }])
    );
    assert_eq!(
        json["removed"],
        serde_json::json!([{ "path": "removed.txt", "size_bytes": 10 }])
    );
    assert_eq!(
        json["modified"],
        serde_json::json!([{
            "path": "changed.txt",
            "old_size_bytes": 7,
            "new_size_bytes": 18
        }])
    );
    assert_eq!(json["unchanged_count"], 1);
}

#[test]
fn runs_of_different_projects_and_unknown_runs_are_refused() {
    let (_data, mut connection) = database();
    let (_first_source, first_root) = project(&[("a.txt", "a\n")]);
    let (_second_source, second_root) = project(&[("b.txt", "b\n")]);
    let first_out = tempfile::tempdir().unwrap();
    let second_out = tempfile::tempdir().unwrap();
    let first = export(&mut connection, &first_root, first_out.path());
    let second = export(&mut connection, &second_root, second_out.path());

    assert!(compare_export_runs_from(&connection, first, second).is_err());
    assert!(compare_export_runs_from(&connection, first, 9_999).is_err());
}

#[test]
fn an_unknown_project_has_an_empty_history_and_the_limit_is_clamped() {
    let (_data, mut connection) = database();
    let (_source, root) = project(&[("a.txt", "a\n")]);
    let out = tempfile::tempdir().unwrap();
    export(&mut connection, &root, out.path());
    let (_other, other_root) = project(&[]);

    let unknown =
        fetch_history_from(&connection, Some(&other_root.display().to_string()), None).unwrap();
    assert!(unknown.runs.is_empty());
    // Zero would return nothing at all; it is raised to one.
    let clamped = fetch_history_from(&connection, None, Some(0)).unwrap();
    assert_eq!(clamped.runs.len(), 1);
}

#[test]
fn the_limit_is_clamped_into_a_sane_range() {
    // Guards the arithmetic rather than the database: `0` would return nothing at all,
    // and an unbounded value would let a page request the whole table.
    assert_eq!(0usize.clamp(1, MAX_LIMIT), 1);
    assert_eq!(5000usize.clamp(1, MAX_LIMIT), 1000);
    assert_eq!(DEFAULT_LIMIT.clamp(1, MAX_LIMIT), DEFAULT_LIMIT);
}

#[test]
fn a_started_at_timestamp_renders_as_a_readable_utc_string() {
    // What the History table shows; the raw epoch second is kept alongside it for
    // sorting, so both must come from the same value.
    let rendered = UtcDateTime::from_unix_seconds(1_704_112_496).format_human_utc();
    assert_eq!(rendered, "2024-01-01 12:34:56 UTC");
}
