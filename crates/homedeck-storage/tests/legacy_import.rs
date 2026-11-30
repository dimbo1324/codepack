//! Legacy `.project_exporter_history.json` import through the public API: each way an
//! entry can be skipped, and what an imported one becomes.

use homedeck_storage::{
    ImportReport, StorageError, find_project_id, import_legacy_history, latest_snapshot,
    list_export_runs, open,
};

fn import(
    json: &str,
) -> (
    tempfile::TempDir,
    homedeck_storage::Connection,
    ImportReport,
) {
    let dir = tempfile::tempdir().unwrap();
    let history = dir.path().join("history.json");
    std::fs::write(&history, json).unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let report = import_legacy_history(&history, &mut conn).unwrap();
    (dir, conn, report)
}

#[test]
fn an_empty_array_imports_nothing_and_is_not_an_error() {
    let (_dir, conn, report) = import("[]");
    assert_eq!(report, ImportReport::default());
    assert!(list_export_runs(&conn, None, 10).unwrap().is_empty());
}

#[test]
fn each_missing_or_malformed_required_field_is_skipped_with_its_own_warning() {
    let entries = r#"[
      {"project_name": "P", "generated_at": "2026-01-02 03:04:05"},
      {"source_root": "/p", "generated_at": "2026-01-02 03:04:05"},
      {"source_root": "", "project_name": "P", "generated_at": "2026-01-02 03:04:05"},
      {"source_root": "/p", "project_name": "P"},
      {"source_root": "/p", "project_name": "P", "generated_at": "yesterday"},
      {"source_root": "/p", "project_name": "P", "generated_at": "2026-13-02 03:04:05"},
      {"source_root": "/p", "project_name": "P", "generated_at": "2026-01-02 25:04:05"},
      {"source_root": "/p", "project_name": "P", "generated_at": "2026-01-02 03:04:05", "tokens": "many"},
      "not an object",
      42
    ]"#;
    let (_dir, conn, report) = import(entries);
    assert_eq!(report.imported, 0);
    assert_eq!(report.skipped, 10);
    assert_eq!(report.warnings.len(), 10);
    assert!(report.warnings[0].contains("source_root"));
    assert!(report.warnings[1].contains("project_name"));
    assert!(report.warnings[2].contains("source_root"));
    assert!(report.warnings[3].contains("generated_at"));
    assert!(report.warnings[4].contains("timestamp"));
    assert!(report.warnings[5].contains("timestamp"));
    assert!(report.warnings[6].contains("timestamp"));
    assert!(report.warnings[7].contains("expected legacy history entry shape"));
    assert!(report.warnings[8].contains("expected legacy history entry shape"));
    assert!(report.warnings[0].starts_with("entry 0:"));
    assert!(report.warnings[9].starts_with("entry 9:"));
    assert_eq!(
        find_project_id(&conn, "/p").unwrap(),
        None,
        "a skipped entry creates no project"
    );
}

#[test]
fn an_imported_entry_becomes_a_run_with_archives_and_a_snapshot() {
    let entry = r#"[{
      "generated_at": "2026-01-02 03:04:05",
      "project_name": "Demo",
      "source_root": "/demo",
      "profile": "balanced",
      "safe_export_mode": "safe",
      "diff_export_mode": "all",
      "result": "/out/demo.zip",
      "archives": ["demo.zip", "demo.part2.zip"],
      "copy_stats": {"files_copied": 3},
      "tokens": 120,
      "snapshot": {
        "b.py": {"sha256": "bb", "size": 20, "loc": 2},
        "a.py": {"sha256": "aa", "size": 10, "loc": 1},
        "c.py": {}
      }
    }]"#;
    let (_dir, conn, report) = import(entry);
    assert_eq!(report.imported, 1);
    assert_eq!(report.skipped, 0);

    let runs = list_export_runs(&conn, None, 10).unwrap();
    assert_eq!(runs.len(), 1);
    let run = &runs[0];
    assert_eq!(run.project_name, "Demo");
    assert_eq!(run.project_root, "/demo");
    assert_eq!(
        run.started_at, 1_767_323_045,
        "2026-01-02 03:04:05 read as UTC"
    );
    assert_eq!(run.finished_at, Some(run.started_at));
    assert_eq!(run.files_copied, Some(3));
    assert_eq!(run.tokens_est, Some(120));
    assert_eq!(run.bytes_total, None);
    assert_eq!(run.result_path.as_deref(), Some("/out/demo.zip"));
    assert!(!run.cancelled);
    assert!(run.produced_snapshot);

    let project = find_project_id(&conn, "/demo").unwrap().unwrap();
    let (snapshot, files) = latest_snapshot(&conn, project).unwrap().unwrap();
    assert_eq!(snapshot.file_count, 3);
    assert_eq!(snapshot.bytes_total, 30);
    let listed: Vec<(&str, i64)> = files
        .iter()
        .map(|f| (f.rel_path.as_str(), f.size_bytes))
        .collect();
    assert_eq!(listed, [("a.py", 10), ("b.py", 20), ("c.py", 0)]);
    assert_eq!(
        files[2].sha256, "",
        "a missing hash is stored empty, not invented"
    );

    let parts: i64 = conn
        .query_row("SELECT COUNT(*) FROM archive_part", [], |row| row.get(0))
        .unwrap();
    assert_eq!(parts, 2);
}

#[test]
fn a_cancelled_entry_without_a_snapshot_key_records_no_baseline() {
    let entry = r#"[{
      "generated_at": "2026-01-02 03:04:05",
      "project_name": "Demo",
      "source_root": "/demo",
      "cancelled": true
    }]"#;
    let (_dir, conn, report) = import(entry);
    assert_eq!(report.imported, 1);
    let runs = list_export_runs(&conn, None, 10).unwrap();
    assert!(runs[0].cancelled);
    assert!(!runs[0].produced_snapshot);
    let project = find_project_id(&conn, "/demo").unwrap().unwrap();
    assert!(latest_snapshot(&conn, project).unwrap().is_none());
}

#[test]
fn entries_of_one_project_share_a_project_row() {
    let entries = r#"[
      {"generated_at": "2026-01-02 03:04:05", "project_name": "Demo", "source_root": "/demo"},
      {"generated_at": "2026-01-03 03:04:05", "project_name": "Renamed", "source_root": "/demo"}
    ]"#;
    let (_dir, conn, report) = import(entries);
    assert_eq!(report.imported, 2);
    let projects: i64 = conn
        .query_row("SELECT COUNT(*) FROM project", [], |row| row.get(0))
        .unwrap();
    assert_eq!(projects, 1);
}

#[test]
fn importing_the_same_file_twice_duplicates_runs_and_the_caller_must_guard_against_it() {
    let dir = tempfile::tempdir().unwrap();
    let history = dir.path().join("history.json");
    std::fs::write(
        &history,
        r#"[{"generated_at": "2026-01-02 03:04:05", "project_name": "D", "source_root": "/d"}]"#,
    )
    .unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    import_legacy_history(&history, &mut conn).unwrap();
    import_legacy_history(&history, &mut conn).unwrap();
    assert_eq!(list_export_runs(&conn, None, 10).unwrap().len(), 2);
}

#[test]
fn structural_problems_with_the_file_are_hard_errors_of_the_right_kind() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let history = dir.path().join("history.json");

    let missing = import_legacy_history(&history, &mut conn).unwrap_err();
    assert!(matches!(missing, StorageError::Read { .. }));

    std::fs::write(&history, "[{").unwrap();
    let invalid = import_legacy_history(&history, &mut conn).unwrap_err();
    assert!(matches!(
        invalid,
        StorageError::InvalidLegacyHistoryJson { .. }
    ));

    std::fs::write(&history, r#"{"entries": []}"#).unwrap();
    let object = import_legacy_history(&history, &mut conn).unwrap_err();
    assert!(matches!(
        object,
        StorageError::LegacyHistoryNotAnArray { .. }
    ));
    assert!(object.to_string().contains("history.json"));
}
