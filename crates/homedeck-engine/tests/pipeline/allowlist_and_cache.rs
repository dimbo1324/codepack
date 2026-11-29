//! The allowlist and the scan cache in the pipeline.

use super::*;

/// Q26: the file used to be honoured by `scan` and `verify` while the bundle went on
/// reporting what a team had already accepted.
#[test]
fn the_export_pipeline_honours_homedeck_allow() {
    let source = tempfile::tempdir().unwrap();
    project_with_a_reported_secret(source.path());
    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();

    // First run: nothing is accepted yet, so the finding is reported.
    let before = run_once(source.path(), output.path(), &mut conn);
    let before_count = before
        .analytics
        .as_ref()
        .unwrap()
        .scan_result
        .findings
        .len();
    assert!(before_count > 0, "the fixture must produce a finding");
    let accepted = fingerprint_of_first_finding(&before);

    // Now the team accepts it, in the source project where the file belongs.
    fs::write(
        source.path().join(homedeck_core::ALLOWLIST_FILE_NAME),
        format!("[[allow]]\nfingerprint = \"{accepted}\"\nreason = \"reviewed fixture\"\n"),
    )
    .unwrap();

    let output_after = tempfile::tempdir().unwrap();
    let after = run_once(source.path(), output_after.path(), &mut conn);
    let after_findings = &after.analytics.as_ref().unwrap().scan_result.findings;

    assert_eq!(
        after_findings.len(),
        before_count - 1,
        "the accepted finding should be gone and nothing else with it"
    );
    assert!(
        !after_findings
            .iter()
            .any(|finding| homedeck_security::allow::fingerprint_of(finding) == accepted),
        "the accepted finding is still being reported"
    );
    // The summary has to agree with the list it sits above.
    assert_eq!(
        after
            .analytics
            .as_ref()
            .unwrap()
            .scan_result
            .summary
            .total_findings,
        after_findings.len()
    );
}

/// A malformed file must stop the run rather than be ignored: silently skipping it
/// would leave a reviewer believing findings are accepted when they are still reported.
#[test]
fn a_malformed_allowlist_fails_the_export_rather_than_being_ignored() {
    let source = tempfile::tempdir().unwrap();
    project_with_a_reported_secret(source.path());
    fs::write(
        source.path().join(homedeck_core::ALLOWLIST_FILE_NAME),
        "[[allow]]\nfingerprint = \"not-a-fingerprint\"\nreason = \"r\"\n",
    )
    .unwrap();

    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();
    let config = Config::default();
    let cancel = CancellationToken::new();
    let (tx, _rx) = homedeck_core::progress_channel();

    let result = run_export(
        &mut conn,
        source.path(),
        output.path(),
        &config,
        &HashMap::new(),
        &tx,
        &cancel,
    );
    assert!(
        result.is_err(),
        "a broken allowlist must not pass unnoticed"
    );
}

/// The cache exists to make the second run cheaper without making it different.
#[test]
fn a_second_export_fills_the_cache_and_answers_identically() {
    let source = tempfile::tempdir().unwrap();
    project_with_a_reported_secret(source.path());
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();

    let first_out = tempfile::tempdir().unwrap();
    let first = run_once(source.path(), first_out.path(), &mut conn);

    let cached: i64 = conn
        .query_row("SELECT COUNT(*) FROM file_scan_cache", [], |row| row.get(0))
        .unwrap();
    assert!(cached > 0, "the first export must fill the cache");

    let second_out = tempfile::tempdir().unwrap();
    let second = run_once(source.path(), second_out.path(), &mut conn);

    assert_eq!(
        first.analytics.as_ref().unwrap().scan_result,
        second.analytics.as_ref().unwrap().scan_result,
        "a cached run must produce the same findings as the run that filled it"
    );

    // Nothing new to learn from unchanged bytes.
    let after: i64 = conn
        .query_row("SELECT COUNT(*) FROM file_scan_cache", [], |row| row.get(0))
        .unwrap();
    assert_eq!(after, cached);
}

/// Changing a file must not be answered from the cache — the whole risk of a
/// content-addressed store is a stale verdict presented as a current one.
#[test]
fn editing_a_file_produces_a_fresh_verdict() {
    let source = tempfile::tempdir().unwrap();
    fs::write(source.path().join("main.py"), "print('hello')\n").unwrap();
    init_git_repo(source.path());
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();

    let clean_out = tempfile::tempdir().unwrap();
    let clean = run_once(source.path(), clean_out.path(), &mut conn);
    let clean_findings = clean.analytics.as_ref().unwrap().scan_result.findings.len();

    // The same file, now carrying a credential.
    fs::write(
        source.path().join("main.py"),
        "DATABASE_URL = \"postgres://user:hunter2hunter2@db.internal/app\"\n",
    )
    .unwrap();

    let dirty_out = tempfile::tempdir().unwrap();
    let dirty = run_once(source.path(), dirty_out.path(), &mut conn);
    let dirty_findings = dirty.analytics.as_ref().unwrap().scan_result.findings.len();

    assert!(
        dirty_findings > clean_findings,
        "the edit must be seen: {clean_findings} then {dirty_findings}"
    );
}
