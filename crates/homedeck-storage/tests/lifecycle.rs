//! Database lifecycle through the public API: migrating a database that already exists,
//! atomic writes, retention edges and the project and history lookups.

use homedeck_storage::{
    Connection, NewArchivePart, NewExportRun, NewFinding, NewRunFile, NewSnapshot, NewSnapshotFile,
    cleanup_old_runs, export_run_result_path_matches, find_export_run, find_or_create_project,
    find_project_id, find_project_ids, journal_mode, latest_snapshot, list_export_runs,
    load_scan_cache, open, record_export_run, snapshot_for_run, store_scan_cache,
};

fn run(project_id: i64, started_at: i64) -> NewExportRun {
    NewExportRun {
        project_id,
        started_at,
        finished_at: Some(started_at + 1),
        profile: Some("balanced".to_string()),
        safe_mode: Some("safe".to_string()),
        diff_mode: Some("all".to_string()),
        files_copied: Some(2),
        bytes_total: Some(20),
        tokens_est: Some(6),
        redacted_count: Some(0),
        cancelled: false,
        result_path: None,
    }
}

fn finding(file: &str) -> NewFinding {
    NewFinding {
        kind: "potential_secret".to_string(),
        severity: "high".to_string(),
        confidence: "high".to_string(),
        rule_id: "rule".to_string(),
        file: file.to_string(),
        line: Some(1),
        message_redacted: "<REDACTED>".to_string(),
    }
}

fn snapshot_file(path: &str) -> NewSnapshotFile {
    NewSnapshotFile {
        rel_path: path.to_string(),
        sha256: "0".repeat(64),
        size_bytes: 1,
        loc: 1,
        mtime_ns: None,
    }
}

fn count(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

fn schema_version(conn: &Connection) -> i64 {
    conn.query_row("SELECT MAX(version) FROM schema_version", [], |row| {
        row.get(0)
    })
    .unwrap()
}

#[test]
fn a_database_left_at_an_older_schema_is_upgraded_in_place_keeping_its_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("homedeck.db");
    {
        let mut conn = open(&path).unwrap();
        let project = find_or_create_project(&conn, "/repo", "Repo", Some("Rust")).unwrap();
        record_export_run(&mut conn, run(project, 10), &[], &[], &[], None).unwrap();
        conn.execute_batch(
            "DROP TABLE file_scan_cache; DELETE FROM schema_version WHERE version = 2;",
        )
        .unwrap();
        assert_eq!(schema_version(&conn), 1);
    }

    let conn = open(&path).unwrap();
    assert_eq!(schema_version(&conn), 2);
    assert_eq!(
        count(&conn, "export_run"),
        1,
        "existing rows survive the upgrade"
    );
    assert_eq!(count(&conn, "file_scan_cache"), 0);
    assert_eq!(
        count(&conn, "schema_version"),
        2,
        "each version is recorded once"
    );
}

#[test]
fn reopening_a_current_database_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("homedeck.db");
    drop(open(&path).unwrap());
    let conn = open(&path).unwrap();
    assert_eq!(count(&conn, "schema_version"), 2);
    assert_eq!(journal_mode(&conn).unwrap().to_lowercase(), "wal");
}

#[test]
fn opening_a_file_that_is_not_a_database_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("homedeck.db");
    std::fs::write(
        &path,
        "this is definitely not an sqlite file, it is plain text ".repeat(40),
    )
    .unwrap();
    assert!(open(&path).is_err());
}

#[test]
fn opening_beneath_a_missing_directory_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(open(&dir.path().join("nope").join("homedeck.db")).is_err());
}

#[test]
fn foreign_keys_are_enforced() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open(&dir.path().join("homedeck.db")).unwrap();
    let orphan = conn.execute(
        "INSERT INTO finding (run_id, type, severity, confidence, rule_id, file, message_redacted)
         VALUES (999, 't', 's', 'c', 'r', 'f', 'm')",
        [],
    );
    assert!(orphan.is_err());
}

#[test]
fn a_failed_write_leaves_no_partial_run_behind() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let project = find_or_create_project(&conn, "/repo", "Repo", None).unwrap();

    let result = record_export_run(
        &mut conn,
        run(project, 10),
        &[],
        &[finding("a.py")],
        &[],
        Some((
            NewSnapshot {
                created_at: 10,
                file_count: 1,
                bytes_total: 1,
            },
            &[snapshot_file("ok.rs")],
        )),
    );
    assert!(result.is_ok());

    let unknown_project = record_export_run(
        &mut conn,
        run(424_242, 20),
        &[],
        &[finding("b.py")],
        &[],
        None,
    );
    assert!(unknown_project.is_err());
    assert_eq!(count(&conn, "export_run"), 1);
    assert_eq!(count(&conn, "finding"), 1);
}

#[test]
fn every_child_table_is_written_and_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let project = find_or_create_project(&conn, "/repo", "Repo", None).unwrap();
    let files = [
        NewRunFile {
            rel_path: "a.rs".to_string(),
            size_bytes: Some(10),
            loc: Some(2),
            status: Some("included".to_string()),
            group_name: Some("source".to_string()),
        },
        NewRunFile {
            rel_path: "b.rs".to_string(),
            size_bytes: None,
            loc: None,
            status: None,
            group_name: None,
        },
    ];
    let parts = [NewArchivePart {
        part_index: 1,
        archive_name: "out.zip".to_string(),
        compressed_bytes: Some(5),
        groups: None,
    }];
    record_export_run(&mut conn, run(project, 10), &files, &[], &parts, None).unwrap();
    assert_eq!(count(&conn, "run_file"), 2);
    assert_eq!(count(&conn, "archive_part"), 1);
    assert_eq!(count(&conn, "snapshot"), 0);
}

#[test]
fn retention_keeps_the_newest_per_project_and_leaves_other_projects_alone() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let first = find_or_create_project(&conn, "/one", "One", None).unwrap();
    let second = find_or_create_project(&conn, "/two", "Two", None).unwrap();
    for started in [1, 2, 3, 4] {
        record_export_run(
            &mut conn,
            run(first, started),
            &[],
            &[finding("x")],
            &[],
            None,
        )
        .unwrap();
    }
    record_export_run(&mut conn, run(second, 1), &[], &[], &[], None).unwrap();

    assert_eq!(cleanup_old_runs(&conn, first, 2).unwrap(), 2);
    let remaining: Vec<i64> = list_export_runs(&conn, Some(first), 10)
        .unwrap()
        .iter()
        .map(|record| record.started_at)
        .collect();
    assert_eq!(remaining, [4, 3]);
    assert_eq!(
        count(&conn, "finding"),
        2,
        "findings cascade with their runs"
    );
    assert_eq!(list_export_runs(&conn, Some(second), 10).unwrap().len(), 1);

    assert_eq!(cleanup_old_runs(&conn, first, 2).unwrap(), 0, "idempotent");
    assert_eq!(cleanup_old_runs(&conn, first, usize::MAX).unwrap(), 0);
    assert_eq!(cleanup_old_runs(&conn, first, 0).unwrap(), 2);
    assert_eq!(list_export_runs(&conn, Some(second), 10).unwrap().len(), 1);
    assert_eq!(cleanup_old_runs(&conn, 999, 1).unwrap(), 0);
}

#[test]
fn retention_breaks_a_started_at_tie_in_favour_of_the_later_insert() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let project = find_or_create_project(&conn, "/one", "One", None).unwrap();
    let older = record_export_run(&mut conn, run(project, 5), &[], &[], &[], None).unwrap();
    let newer = record_export_run(&mut conn, run(project, 5), &[], &[], &[], None).unwrap();
    cleanup_old_runs(&conn, project, 1).unwrap();
    assert!(find_export_run(&conn, older).unwrap().is_none());
    assert!(find_export_run(&conn, newer).unwrap().is_some());
}

#[test]
fn retention_drops_a_pruned_runs_snapshot_and_its_files() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let project = find_or_create_project(&conn, "/one", "One", None).unwrap();
    let snapshot = |created| {
        (
            NewSnapshot {
                created_at: created,
                file_count: 1,
                bytes_total: 1,
            },
            [snapshot_file("a.rs")],
        )
    };
    let (new_a, files_a) = snapshot(1);
    let old = record_export_run(
        &mut conn,
        run(project, 1),
        &[],
        &[],
        &[],
        Some((new_a, &files_a)),
    )
    .unwrap();
    let (new_b, files_b) = snapshot(2);
    record_export_run(
        &mut conn,
        run(project, 2),
        &[],
        &[],
        &[],
        Some((new_b, &files_b)),
    )
    .unwrap();
    cleanup_old_runs(&conn, project, 1).unwrap();
    assert!(snapshot_for_run(&conn, old).unwrap().is_none());
    assert_eq!(count(&conn, "snapshot"), 1);
    assert_eq!(count(&conn, "snapshot_file"), 1);
    assert_eq!(
        latest_snapshot(&conn, project)
            .unwrap()
            .unwrap()
            .0
            .created_at,
        2
    );
}

#[test]
fn project_lookups_never_create_rows_and_keep_the_given_spelling_order() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open(&dir.path().join("homedeck.db")).unwrap();
    assert_eq!(find_project_id(&conn, "/ghost").unwrap(), None);
    assert!(
        find_project_ids(&conn, &["/ghost".to_string()])
            .unwrap()
            .is_empty()
    );
    assert_eq!(count(&conn, "project"), 0);

    let slash = find_or_create_project(&conn, "C:/work/app", "app", None).unwrap();
    let back = find_or_create_project(&conn, "C:\\work\\app", "app", None).unwrap();
    assert_ne!(
        slash, back,
        "spellings are distinct rows until the caller asks for both"
    );
    let spellings = [
        "C:\\work\\app".to_string(),
        "nope".to_string(),
        "C:/work/app".to_string(),
        "C:\\work\\app".to_string(),
    ];
    assert_eq!(find_project_ids(&conn, &spellings).unwrap(), [back, slash]);
    assert!(find_project_ids(&conn, &[]).unwrap().is_empty());
}

#[test]
fn find_or_create_keeps_the_first_name_and_stack() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open(&dir.path().join("homedeck.db")).unwrap();
    let id = find_or_create_project(&conn, "/p", "First", Some("Rust")).unwrap();
    let again = find_or_create_project(&conn, "/p", "Second", None).unwrap();
    assert_eq!(id, again);
    let (name, stack): (String, Option<String>) = conn
        .query_row(
            "SELECT name, primary_stack FROM project WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(name, "First");
    assert_eq!(stack.as_deref(), Some("Rust"));
}

#[test]
fn history_listing_handles_limits_and_unknown_ids() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let project = find_or_create_project(&conn, "/p", "P", None).unwrap();
    for started in 1..=5 {
        record_export_run(&mut conn, run(project, started), &[], &[], &[], None).unwrap();
    }
    assert!(list_export_runs(&conn, None, 0).unwrap().is_empty());
    let two = list_export_runs(&conn, None, 2).unwrap();
    assert_eq!(two.iter().map(|r| r.started_at).collect::<Vec<_>>(), [5, 4]);
    assert_eq!(list_export_runs(&conn, None, 100).unwrap().len(), 5);
    assert!(
        list_export_runs(&conn, Some(project + 99), 10)
            .unwrap()
            .is_empty()
    );
    assert!(find_export_run(&conn, 987_654).unwrap().is_none());
    assert!(find_export_run(&conn, -1).unwrap().is_none());
}

#[test]
fn result_path_matching_needs_a_file_that_still_exists_and_ignores_unrelated_rows() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let project = find_or_create_project(&conn, "/p", "P", None).unwrap();

    let bundle = dir.path().join("a.zip");
    std::fs::write(&bundle, b"zip").unwrap();
    let bundle = bundle.canonicalize().unwrap();
    let mut produced = run(project, 1);
    produced.result_path = Some(bundle.display().to_string());
    record_export_run(&mut conn, produced, &[], &[], &[], None).unwrap();
    let mut gone = run(project, 2);
    gone.result_path = Some(dir.path().join("deleted.zip").display().to_string());
    record_export_run(&mut conn, gone, &[], &[], &[], None).unwrap();

    assert!(export_run_result_path_matches(&conn, &bundle).unwrap());
    let other = dir.path().join("b.zip");
    std::fs::write(&other, b"zip").unwrap();
    assert!(!export_run_result_path_matches(&conn, &other.canonicalize().unwrap()).unwrap());
    assert!(
        !export_run_result_path_matches(&conn, &dir.path().join("deleted.zip")).unwrap(),
        "a recorded file that no longer exists cannot be proven to be the target"
    );
    assert!(!export_run_result_path_matches(&conn, std::path::Path::new("")).unwrap());
}

#[test]
fn snapshot_files_come_back_in_path_order_and_the_latest_wins_a_created_at_tie() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let project = find_or_create_project(&conn, "/p", "P", None).unwrap();
    let files = [
        snapshot_file("z.rs"),
        snapshot_file("a.rs"),
        snapshot_file("m/b.rs"),
    ];
    let meta = || NewSnapshot {
        created_at: 50,
        file_count: 3,
        bytes_total: 3,
    };
    record_export_run(
        &mut conn,
        run(project, 1),
        &[],
        &[],
        &[],
        Some((meta(), &files[..1])),
    )
    .unwrap();
    let second = record_export_run(
        &mut conn,
        run(project, 2),
        &[],
        &[],
        &[],
        Some((meta(), &files)),
    )
    .unwrap();

    let (snapshot, stored) = latest_snapshot(&conn, project).unwrap().unwrap();
    assert_eq!(snapshot.run_id, Some(second));
    let paths: Vec<&str> = stored.iter().map(|file| file.rel_path.as_str()).collect();
    assert_eq!(paths, ["a.rs", "m/b.rs", "z.rs"]);
    assert!(latest_snapshot(&conn, project + 1).unwrap().is_none());
    assert!(snapshot_for_run(&conn, -5).unwrap().is_none());
}

#[test]
fn scan_cache_load_visits_every_entry_and_an_empty_store_is_harmless() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
    let mut seen = Vec::new();
    load_scan_cache(&conn, |key, json| seen.push((key, json))).unwrap();
    assert!(seen.is_empty());

    let entries: Vec<(String, String)> = (0..3)
        .map(|index| (format!("key{index}"), format!("[{index}]")))
        .collect();
    store_scan_cache(&mut conn, &entries, &[]).unwrap();
    load_scan_cache(&conn, |key, json| seen.push((key, json))).unwrap();
    seen.sort();
    assert_eq!(seen, entries);
}
