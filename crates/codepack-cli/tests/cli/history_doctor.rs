//! `history` and `doctor`.

use super::*;

#[test]
fn history_on_a_fresh_machine_is_empty_rather_than_an_error() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["--json", "history"]);
    assert_eq!(code(&output), 0);
    assert!(json(&output)["runs"].as_array().unwrap().is_empty());
}

#[test]
fn history_for_a_never_exported_project_lists_nothing_and_creates_no_record() {
    let sandbox = Sandbox::new();
    let project = sandbox.project().display().to_string();

    let listed = json(&sandbox.run(&["--json", "history", "--path", &project]));
    assert!(listed["runs"].as_array().unwrap().is_empty());

    // The `runs` list alone cannot prove the second half of this test's name:
    // `list_export_runs` joins runs to projects, so a stray project row carrying no
    // runs would never appear there. Ask the table directly.
    for database in find_databases(sandbox.home.path()) {
        let conn = rusqlite::Connection::open(&database).unwrap();
        let projects: i64 = conn
            .query_row("SELECT COUNT(*) FROM project", [], |row| row.get(0))
            .unwrap();
        assert_eq!(
            projects,
            0,
            "a read-only command registered a project in {}",
            database.display()
        );
    }
}

#[test]
fn doctor_states_the_privacy_guarantee_and_lists_the_presets() {
    let sandbox = Sandbox::new();
    let report = json(&sandbox.run(&["--json", "doctor"]));

    assert!(report["network_access"].as_str().unwrap().contains("local"));
    // Every preset the binary knows, not a fixed five: `ai_presets()` pins the legacy
    // five and its own additions, and duplicating that count here would only mean two
    // places to update.
    let listed = report["presets"].as_array().unwrap();
    assert!(!listed.is_empty(), "doctor listed no presets at all");
    assert_eq!(listed.len(), codepack_core::config::ai_presets().len());
    assert_eq!(report["project_config_file"], ".codepack.toml");
    // No `--collect-logs` was passed: the field is absent entirely, not `null`.
    assert!(report.get("log_collection").is_none());
    // No export has run in this sandbox yet, so there is no database to open — the
    // journal mode field must be absent entirely too, not `null` (audit 2026-09-07, Q-8).
    assert!(report["paths"].get("database_journal_mode").is_none());
}

/// Audit 2026-09-07, Q-8: the WAL-fallback degradation `enable_wal` deliberately never
/// fails on is made observable through `doctor` rather than left silent.
#[test]
fn doctor_reports_the_journal_mode_once_a_database_exists() {
    let sandbox = Sandbox::new();
    // Any command that opens the history database creates it; `history` is the
    // cheapest one that does not need a real export first.
    let created = sandbox.run(&["--json", "history"]);
    assert_eq!(code(&created), 0, "stderr:\n{}", stderr(&created));

    let report = json(&sandbox.run(&["--json", "doctor"]));
    let mode = report["paths"]["database_journal_mode"]
        .as_str()
        .unwrap_or_else(|| panic!("paths.database_journal_mode missing or not a string: {report}"));
    assert_eq!(mode.to_lowercase(), "wal");
}

#[test]
fn doctor_collect_logs_copies_the_activity_log_an_export_just_wrote() {
    let sandbox = Sandbox::new();
    let project = sandbox.project().display().to_string();
    let out = sandbox.out().display().to_string();
    let collected = sandbox.project().join("collected-logs");

    let exported = sandbox.run(&["--json", "export", &project, "--out", &out]);
    assert_eq!(code(&exported), 0);

    let report = json(&sandbox.run(&[
        "--json",
        "doctor",
        "--collect-logs",
        &collected.display().to_string(),
    ]));

    let files = report["log_collection"]["files"].as_array().unwrap();
    assert!(
        !files.is_empty(),
        "the export just ran should have left at least one log file: {report}"
    );
    for file in files {
        let copied = collected.join(file.as_str().unwrap());
        assert!(
            copied.is_file(),
            "{} should have been copied",
            copied.display()
        );
    }
}

#[test]
fn history_compare_lists_what_changed_between_two_exports() {
    let sandbox = Sandbox::new();
    let project = sandbox.project().display().to_string();
    let out = sandbox.out().display().to_string();
    let export = || {
        let output = sandbox.run(&["--json", "export", &project, "--out", &out]);
        assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
        let listed = json(&sandbox.run(&["--json", "history"]));
        listed["runs"][0]["run_id"].as_i64().unwrap().to_string()
    };
    let base = export();
    std::fs::remove_file(sandbox.project().join("requirements.txt")).unwrap();
    std::fs::write(sandbox.project().join("src/main.py"), "print('bye')\n").unwrap();
    std::fs::write(sandbox.project().join("src/new.py"), "x = 1\n").unwrap();
    let target = export();

    let output = sandbox.run(&["--json", "history", "--compare", &base, &target]);

    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    let report = json(&output);
    assert_eq!(report["command"], "history_compare");
    assert_eq!(report["base_run_id"].to_string(), base);
    assert_eq!(report["target_run_id"].to_string(), target);
    assert_eq!(
        report["added"],
        serde_json::json!([{ "path": "src/new.py", "size_bytes": 6 }])
    );
    assert_eq!(report["removed"][0]["path"], "requirements.txt");
    assert_eq!(report["modified"][0]["path"], "src/main.py");
    assert!(report["modified"][0]["old_size_bytes"].is_u64());
    assert!(report["modified"][0]["new_size_bytes"].is_u64());
    assert_eq!(report["unchanged_count"], 1);

    let human = sandbox.run(&["history", "--compare", &base, &target]);
    let text = stdout(&human);
    assert!(
        text.contains("1 added, 1 removed, 1 modified, 1 unchanged"),
        "{text}"
    );
    assert!(text.contains("+ src/new.py"), "{text}");
    assert!(text.contains("- requirements.txt"), "{text}");
    assert!(text.contains("~ src/main.py"), "{text}");
}

#[test]
fn history_compare_of_an_unknown_run_is_an_error_that_names_it() {
    let sandbox = Sandbox::new();

    let output = sandbox.run(&["history", "--compare", "41", "42"]);

    assert_eq!(code(&output), 1);
    assert!(stderr(&output).contains("#41"), "{}", stderr(&output));
}
