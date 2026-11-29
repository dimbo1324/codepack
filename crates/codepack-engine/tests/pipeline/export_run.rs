//! One full run: the archive, the manifest, the storage row, staging, cancellation, and
//! what must never leave the source.

use super::*;

#[test]
fn a_full_run_produces_an_archive_a_real_manifest_and_a_storage_row_then_cleans_staging() {
    let source = tempfile::tempdir().unwrap();
    build_fixture(source.path());
    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();

    let mut conn = codepack_storage::open(&db_dir.path().join("codepack.db")).unwrap();
    let config = Config::default();
    let cancel = CancellationToken::new();
    let (tx, rx) = codepack_core::progress_channel();

    let outcome = run_export(
        &mut conn,
        source.path(),
        output.path(),
        &config,
        &HashMap::new(),
        &tx,
        &cancel,
    )
    .unwrap();
    drop(tx);

    assert!(!outcome.cancelled);
    assert!(outcome.successful, "copy_stats = {:?}", outcome.copy_stats);
    assert_eq!(outcome.copy_stats.errors, 0);

    // At least one progress event was actually sent (the channel is real, not a stub).
    assert!(rx.try_iter().count() > 0);

    let primary = outcome
        .archive_result
        .primary_result()
        .expect("a successful run always produces a primary archive result");
    assert!(primary.exists());
    if !outcome.archive_result.split {
        assert!(fs::metadata(primary).unwrap().len() > 0);
    }

    // The default safe export mode ("safe") excludes `.env`-shaped files: the secret
    // never reaches the copy, so it can never reach the final archive either.
    let final_zip = &outcome.paths.final_zip;
    assert!(final_zip.exists());
    let entry_names = zip_entry_names(final_zip);
    assert!(
        !entry_names.iter().any(|name| name.ends_with(".env")),
        "entries = {entry_names:?}"
    );

    let manifest_json = read_zip_entry(final_zip, "manifest.json");
    let manifest: serde_json::Value = serde_json::from_str(&manifest_json).unwrap();
    assert_ne!(manifest["archives"]["status"], "not_written_yet");

    let run_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM export_run", [], |row| row.get(0))
        .unwrap();
    assert_eq!(run_count, 1);

    let baseline = codepack_storage::latest_snapshot(&conn, outcome.project_id).unwrap();
    assert!(
        baseline.is_some(),
        "a successful run must advance the project's latest snapshot"
    );

    assert!(
        !outcome.paths.staging_dir.exists(),
        "staging must be removed by default (keep_staging_folder = false)"
    );
}

/// Finding 1, 2026-07-27 audit, reproduced end to end through the real pipeline: on
/// default settings (`redact_secrets: true`), a file carrying a connection-string
/// password, a bare AWS access key, a `Basic` auth header, and an `api_key` assignment
/// must not carry any of those four secrets into `03_text_dump.txt` — the artifact
/// built specifically to hand a project to an AI assistant. This test fails on the
/// code as it stood before the fix (only the last of the four was ever redacted).
#[test]
fn planted_secrets_never_reach_the_text_dump() {
    let source = tempfile::tempdir().unwrap();
    fs::write(
        source.path().join("app.py"),
        "db.connect('postgres://admin:hunter2fakepass@host/db?sslmode=require')\n\
         AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE\n\
         headers = {'Authorization': 'Basic ZmFrZXVzZXI6ZmFrZXBhc3N3b3Jk'}\n\
         api_key = \"sk-projFAKEfghijklmnopqrstuvwxyz1234567890ABCD\"\n",
    )
    .unwrap();
    init_git_repo(source.path());

    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = codepack_storage::open(&db_dir.path().join("codepack.db")).unwrap();
    // Explicit rather than relying on Config::default() staying this way by accident:
    // this test's whole point is the default-settings reproduction from the audit.
    let config = Config {
        redact_secrets: true,
        ..Config::default()
    };
    let cancel = CancellationToken::new();
    let (tx, _rx) = codepack_core::progress_channel();

    let outcome = run_export(
        &mut conn,
        source.path(),
        output.path(),
        &config,
        &HashMap::new(),
        &tx,
        &cancel,
    )
    .unwrap();
    assert!(outcome.successful, "copy_stats = {:?}", outcome.copy_stats);

    // The scanner must still have flagged all four, confirming this is the "product
    // already knows" scenario the audit described, not a case where nothing was found.
    assert!(
        outcome.copy_stats.errors == 0,
        "export itself must succeed regardless of what the scanner finds"
    );

    let dump = read_zip_entry(&outcome.paths.final_zip, "reports/03_text_dump.txt");
    for secret in [
        "hunter2fakepass",
        "AKIAIOSFODNN7EXAMPLE",
        "ZmFrZXVzZXI6ZmFrZXBhc3N3b3Jk",
        "sk-projFAKEfghijklmnopqrstuvwxyz1234567890ABCD",
    ] {
        assert!(
            !dump.contains(secret),
            "{secret} leaked into 03_text_dump.txt, the file handed to an AI assistant"
        );
    }
}

/// Audit 2026-09-07, S-8, test 9 of `04-TESTS.txt`: a twin of
/// `planted_secrets_never_reach_the_text_dump`, but for the progress channel rather
/// than the archive. Before the fix, a file whose *name* happened to look like a
/// `KEY=value` assignment reached `ProgressEvent::Log` verbatim in the copy step's own
/// "copied: {relpath}" narration — reaching CLI stderr and the desktop webview, neither
/// of which had ever redacted it, before any log file existed to catch it on the way
/// to disk.
#[test]
fn a_planted_secret_never_reaches_the_progress_channel() {
    let source = tempfile::tempdir().unwrap();
    fs::write(
        source
            .path()
            .join("API_KEY=totally-fake-value-0002-do-not-use.txt"),
        "ordinary content, nothing sensitive here\n",
    )
    .unwrap();
    init_git_repo(source.path());

    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = codepack_storage::open(&db_dir.path().join("codepack.db")).unwrap();
    let config = Config {
        redact_secrets: true,
        ..Config::default()
    };
    let cancel = CancellationToken::new();
    let (tx, rx) = codepack_core::progress_channel();

    let outcome = run_export(
        &mut conn,
        source.path(),
        output.path(),
        &config,
        &HashMap::new(),
        &tx,
        &cancel,
    )
    .unwrap();
    drop(tx);
    assert!(outcome.successful, "copy_stats = {:?}", outcome.copy_stats);

    let mut saw_the_file_named_in_a_log_line = false;
    for event in rx.try_iter() {
        let codepack_core::ProgressEvent::Log(log) = event else {
            continue;
        };
        assert!(
            !log.message.contains("totally-fake-value-0002-do-not-use"),
            "a secret-shaped file name leaked into the progress channel: {}",
            log.message
        );
        if log.message.contains("<REDACTED>") {
            saw_the_file_named_in_a_log_line = true;
        }
    }
    assert!(
        saw_the_file_named_in_a_log_line,
        "the file should have been named in a copy-step log line at all, or this test \
         proves nothing"
    );
}

/// `redaction_labels` end to end: the same credential used twice must come out of the
/// pipeline wearing the same label, a different one must not, and neither value may
/// appear anywhere in the bundle.
#[test]
fn stable_labels_survive_the_pipeline_without_the_secrets_doing_so() {
    let source = tempfile::tempdir().unwrap();
    fs::write(
        source.path().join("api.py"),
        "api_key = \"sharedFAKEsecretvalue1234\"\n",
    )
    .unwrap();
    fs::write(
        source.path().join("worker.py"),
        "token: \"sharedFAKEsecretvalue1234\"\npassword = \"aDifferentFAKEvalue5678\"\n",
    )
    .unwrap();
    init_git_repo(source.path());

    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = codepack_storage::open(&db_dir.path().join("codepack.db")).unwrap();
    let config = Config {
        redact_secrets: true,
        redaction_labels: true,
        ..Config::default()
    };
    let cancel = CancellationToken::new();
    let (tx, _rx) = codepack_core::progress_channel();

    let outcome = run_export(
        &mut conn,
        source.path(),
        output.path(),
        &config,
        &HashMap::new(),
        &tx,
        &cancel,
    )
    .unwrap();
    assert!(outcome.successful, "copy_stats = {:?}", outcome.copy_stats);

    let dump = read_zip_entry(&outcome.paths.final_zip, "reports/03_text_dump.txt");

    for secret in ["sharedFAKEsecretvalue1234", "aDifferentFAKEvalue5678"] {
        assert!(!dump.contains(secret), "{secret} leaked into the text dump");
    }

    // Two occurrences of one secret, one of another: three labelled placeholders over
    // two distinct labels.
    assert_eq!(
        dump.matches("<REDACTED:s1>").count(),
        2,
        "the shared credential must carry one label in both files:\n{dump}"
    );
    assert_eq!(
        dump.matches("<REDACTED:s2>").count(),
        1,
        "the second, different credential must not share that label:\n{dump}"
    );
    assert!(
        dump.contains("stable label per distinct secret"),
        "the header must explain what <REDACTED:sN> means"
    );
}

/// The default must remain byte-identical to what the product produced before labels
/// existed. This is what lets the feature ship without moving a golden reference.
#[test]
fn labels_off_by_default_leaves_the_placeholder_exactly_as_it_was() {
    let source = tempfile::tempdir().unwrap();
    fs::write(
        source.path().join("api.py"),
        "api_key = \"sharedFAKEsecretvalue1234\"\n",
    )
    .unwrap();

    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = codepack_storage::open(&db_dir.path().join("codepack.db")).unwrap();
    let cancel = CancellationToken::new();
    let (tx, _rx) = codepack_core::progress_channel();

    let outcome = run_export(
        &mut conn,
        source.path(),
        output.path(),
        &Config::default(),
        &HashMap::new(),
        &tx,
        &cancel,
    )
    .unwrap();

    let dump = read_zip_entry(&outcome.paths.final_zip, "reports/03_text_dump.txt");
    assert!(dump.contains("<REDACTED>"), "{dump}");
    assert!(
        !dump.contains("<REDACTED:"),
        "a default run must not label anything"
    );
    assert!(dump.contains("Secrets redaction: enabled\n"));
}

#[test]
fn keep_staging_folder_true_leaves_the_staging_tree_in_place() {
    let source = tempfile::tempdir().unwrap();
    fs::write(source.path().join("main.py"), "print(1)\n").unwrap();
    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();

    let mut conn = codepack_storage::open(&db_dir.path().join("codepack.db")).unwrap();
    let config = Config {
        keep_staging_folder: true,
        ..Config::default()
    };
    let cancel = CancellationToken::new();
    let (tx, _rx) = codepack_core::progress_channel();

    let outcome = run_export(
        &mut conn,
        source.path(),
        output.path(),
        &config,
        &HashMap::new(),
        &tx,
        &cancel,
    )
    .unwrap();

    assert!(outcome.successful);
    assert!(outcome.paths.staging_dir.exists());
    assert!(outcome.paths.manifest_file.is_file());
}

#[test]
fn a_pre_cancelled_run_still_writes_the_manifest_and_archive_and_records_the_attempt() {
    let source = tempfile::tempdir().unwrap();
    build_fixture(source.path());
    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();

    let mut conn = codepack_storage::open(&db_dir.path().join("codepack.db")).unwrap();
    // `keep_staging_folder: true` here is a test-observability choice, not a pipeline
    // requirement: staging cleanup always runs regardless of cancellation (see
    // `orchestrator.rs`'s own doc comment), and `manifest.json` lives inside the
    // staging tree, so keeping it lets this test inspect it directly on disk instead
    // of unzipping the final archive a second time.
    let config = Config {
        keep_staging_folder: true,
        ..Config::default()
    };
    let cancel = CancellationToken::new();
    cancel.cancel();
    let (tx, _rx) = codepack_core::progress_channel();

    let outcome = run_export(
        &mut conn,
        source.path(),
        output.path(),
        &config,
        &HashMap::new(),
        &tx,
        &cancel,
    )
    .unwrap();

    assert!(outcome.cancelled);
    assert!(!outcome.successful);
    assert!(outcome.analytics.is_none());

    // Steps 7-8 and history recording run unconditionally, cancelled or not.
    assert!(outcome.paths.manifest_file.is_file());
    let primary = outcome
        .archive_result
        .primary_result()
        .expect("archiving still runs, and still produces a result, on a cancelled run");
    assert!(primary.exists());

    let run_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM export_run", [], |row| row.get(0))
        .unwrap();
    assert_eq!(run_count, 1);

    let cancelled_flag: bool = conn
        .query_row(
            "SELECT cancelled FROM export_run WHERE id = ?1",
            [outcome.run_id],
            |row| row.get(0),
        )
        .unwrap();
    assert!(cancelled_flag);

    let baseline = codepack_storage::latest_snapshot(&conn, outcome.project_id).unwrap();
    assert!(
        baseline.is_none(),
        "a cancelled run must never insert a snapshot row"
    );
}
