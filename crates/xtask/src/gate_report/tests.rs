use super::*;
#[test]
fn a_successful_run_summarizes_every_section_with_its_own_timing() {
    let root = tempfile::tempdir().unwrap();
    let mut report = GateReport::start(root.path()).unwrap();
    report
        .record(
            "format",
            true,
            Duration::from_millis(1200),
            None,
            Vec::new(),
        )
        .unwrap();
    report
        .record(
            "clippy",
            true,
            Duration::from_millis(4300),
            None,
            Vec::new(),
        )
        .unwrap();

    let summary = report.render_summary(true);
    assert!(summary.contains("format"));
    assert!(summary.contains("1.2s"));
    assert!(summary.contains("clippy"));
    assert!(summary.contains("4.3s"));
    assert!(summary.contains("result: ok"));
}

#[test]
fn a_failed_section_is_named_in_the_result_line() {
    let root = tempfile::tempdir().unwrap();
    let mut report = GateReport::start(root.path()).unwrap();
    report
        .record("format", true, Duration::from_millis(100), None, Vec::new())
        .unwrap();
    report
        .record(
            "clippy",
            false,
            Duration::from_millis(200),
            None,
            Vec::new(),
        )
        .unwrap();

    let summary = report.render_summary(false);
    assert!(summary.contains("FAILED"));
    assert!(summary.contains("result: FAILED (clippy)"));
}

#[test]
fn failed_test_names_are_listed_under_the_tests_section() {
    let root = tempfile::tempdir().unwrap();
    let mut report = GateReport::start(root.path()).unwrap();
    report
        .record(
            "tests",
            false,
            Duration::from_secs(3),
            Some("cargo output"),
            vec!["module::a_test_that_broke".to_string()],
        )
        .unwrap();

    let summary = report.render_summary(false);
    assert!(summary.contains("module::a_test_that_broke"));
}

#[test]
fn a_section_name_with_punctuation_slugs_without_doubled_dashes() {
    assert_eq!(slug("format (ai-api)"), "format-ai-api");
    assert_eq!(slug("network isolation"), "network-isolation");
}

#[test]
fn a_command_section_writes_its_own_log_file() {
    let root = tempfile::tempdir().unwrap();
    let mut report = GateReport::start(root.path()).unwrap();
    report
        .record(
            "format",
            true,
            Duration::from_millis(1),
            Some("all good"),
            Vec::new(),
        )
        .unwrap();

    let logged = std::fs::read_to_string(report.dir.join("01-format.log")).unwrap();
    assert_eq!(logged, "all good");
}

#[test]
fn a_timed_only_section_writes_no_log_file() {
    let root = tempfile::tempdir().unwrap();
    let mut report = GateReport::start(root.path()).unwrap();
    report
        .record(
            "agents sync",
            true,
            Duration::from_millis(1),
            None,
            Vec::new(),
        )
        .unwrap();

    let entries: Vec<_> = std::fs::read_dir(&report.dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(entries.is_empty(), "{entries:?}");
}

#[test]
fn finish_writes_the_summary_file_and_a_latest_copy() {
    let root = tempfile::tempdir().unwrap();
    let mut report = GateReport::start(root.path()).unwrap();
    report
        .record(
            "format",
            true,
            Duration::from_millis(1),
            Some("ok"),
            Vec::new(),
        )
        .unwrap();

    report.finish(true);

    assert!(report.dir.join("00-summary.txt").is_file());
    let latest = root.path().join("target/gate-logs/latest");
    assert!(latest.join("00-summary.txt").is_file());
    assert!(latest.join("01-format.log").is_file());
}

#[test]
fn a_run_past_the_kept_limit_deletes_the_oldest_first() {
    let root = tempfile::tempdir().unwrap();
    let gate_logs = root.path().join("target/gate-logs");
    std::fs::create_dir_all(&gate_logs).unwrap();
    for index in 0..(KEPT_RUNS + 3) {
        std::fs::create_dir_all(gate_logs.join(format!("2026-01-01T00-00-{index:02}Z"))).unwrap();
    }

    rotate_old_runs(root.path()).unwrap();

    let remaining: Vec<String> = std::fs::read_dir(&gate_logs)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(remaining.len(), KEPT_RUNS);
    assert!(!remaining.contains(&"2026-01-01T00-00-00Z".to_string()));
    assert!(remaining.contains(&format!("2026-01-01T00-00-{:02}Z", KEPT_RUNS + 2)));
}

#[test]
fn latest_is_never_counted_or_deleted_as_a_run() {
    let root = tempfile::tempdir().unwrap();
    let gate_logs = root.path().join("target/gate-logs");
    std::fs::create_dir_all(gate_logs.join("latest")).unwrap();
    for index in 0..(KEPT_RUNS + 3) {
        std::fs::create_dir_all(gate_logs.join(format!("2026-01-01T00-00-{index:02}Z"))).unwrap();
    }

    rotate_old_runs(root.path()).unwrap();

    assert!(gate_logs.join("latest").is_dir());
}

#[test]
fn junit_xml_names_every_failed_test_as_its_own_case() {
    let xml = junit_xml(
        "test result: FAILED. 8 passed; 2 failed; 0 ignored\n",
        Duration::from_secs(2),
        &["a::b".to_string(), "c::d".to_string()],
    );
    assert!(xml.contains("tests=\"10\""));
    assert!(xml.contains("failures=\"2\""));
    assert!(xml.contains("name=\"a::b\""));
    assert!(xml.contains("name=\"c::d\""));
}

#[test]
fn junit_xml_escapes_a_test_name_that_carries_xml_metacharacters() {
    // Rust identifiers cannot literally carry `<`/`&`, but a generic-parameter or
    // doctest-derived name can render with them, and the writer must not produce
    // invalid XML either way.
    let xml = junit_xml(
        "test result: FAILED. 0 passed; 1 failed; 0 ignored\n",
        Duration::from_secs(1),
        &["a<B> & c".to_string()],
    );
    assert!(xml.contains("a&lt;B&gt; &amp; c"));
    assert!(!xml.contains("a<B>"));
}

#[test]
fn junit_xml_sums_every_binarys_own_result_line_into_one_total() {
    let xml = junit_xml(
        "running 3 tests\n\
         test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\
         running 5 tests\n\
         test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n",
        Duration::from_secs(4),
        &[],
    );
    assert!(xml.contains("tests=\"8\""), "{xml}");
    assert!(xml.contains("failures=\"0\""), "{xml}");
}

#[test]
fn junit_xml_never_claims_zero_tests_ran_when_named_failures_exist() {
    // If cargo's own summary-line format ever changed underneath the parser, a
    // silent "tests=\"0\"" on a run that actually failed would read as a green,
    // empty suite to a JUnit-consuming dashboard — worse than an undercount.
    let xml = junit_xml(
        "this does not look like cargo's own output at all\n",
        Duration::from_secs(1),
        &["a::known_failure".to_string()],
    );
    assert!(xml.contains("tests=\"1\""), "{xml}");
    assert!(xml.contains("failures=\"1\""), "{xml}");
}
