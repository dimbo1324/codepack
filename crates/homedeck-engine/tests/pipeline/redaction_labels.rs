//! Redaction labels across the whole bundle, and credentials that must not reach any
//! artifact.

use super::*;

/// With `redaction_labels` on, the labels have to reach the scanner's own artifacts —
/// the gap Q34 named — and never the value itself.
#[test]
fn redaction_labels_reach_the_security_scan_report() {
    let source = tempfile::tempdir().unwrap();
    fs::write(
        source.path().join("settings.py"),
        "DATABASE_URL = \"postgres://user:hunter2hunter2@db.internal/app\"\n",
    )
    .unwrap();
    init_git_repo(source.path());

    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();
    let config = Config {
        redaction_labels: true,
        keep_staging_folder: true,
        ..Config::default()
    };
    let cancel = CancellationToken::new();
    let (tx, _rx) = homedeck_core::progress_channel();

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

    let report =
        fs::read_to_string(outcome.paths.insights_dir.join("06_security_scan.json")).unwrap();
    assert!(
        report.contains("<REDACTED:s") || report.contains("<REDACTED_SECRET:s"),
        "no label reached the scan report"
    );
    assert!(
        !report.contains("hunter2hunter2"),
        "invariant I3: the value must never reach an artifact"
    );
}

/// And with the flag off — the default — the report is byte for byte what it always was.
#[test]
fn labels_off_leaves_the_scan_report_unlabelled() {
    let source = tempfile::tempdir().unwrap();
    fs::write(
        source.path().join("settings.py"),
        "DATABASE_URL = \"postgres://user:hunter2hunter2@db.internal/app\"\n",
    )
    .unwrap();
    init_git_repo(source.path());

    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();
    let outcome = run_once(source.path(), output.path(), &mut conn);

    let report =
        fs::read_to_string(outcome.paths.insights_dir.join("06_security_scan.json")).unwrap();
    assert!(!report.contains("<REDACTED:s"));
    assert!(!report.contains("<REDACTED_SECRET:s"));
    assert!(!report.contains("hunter2hunter2"));
}

/// The promise labels exist to keep: one credential carries one label across every
/// artifact in the bundle.
///
/// This is the regression test for a defect the scanner's own tests exposed. Redaction
/// runs in more than one pass, and the later pass used to treat an existing
/// `<REDACTED:s1>` as a fresh secret and issue `s2` — so `03_text_dump.txt` and
/// `06_security_scan.json` disagreed about the same value, which is exactly the question
/// a reader uses the labels to answer.
#[test]
fn one_credential_carries_one_label_across_the_whole_bundle() {
    fn labels_in(text: &str) -> std::collections::BTreeSet<String> {
        let mut found = std::collections::BTreeSet::new();
        for prefix in ["<REDACTED:", "<REDACTED_SECRET:"] {
            let mut from = 0usize;
            while let Some(at) = text[from..].find(prefix) {
                let start = from + at;
                let Some(offset) = text[start..].find('>') else {
                    break;
                };
                let label = &text[start..start + offset + 1];
                // The dump's header explains the notation with a literal `<REDACTED:sN>`;
                // that is a legend, not a label, so only `s` followed by digits counts.
                let number = label.rsplit(':').next().unwrap_or("").trim_end_matches('>');
                if let Some(digits) = number.strip_prefix('s')
                    && !digits.is_empty()
                    && digits.bytes().all(|byte| byte.is_ascii_digit())
                {
                    found.insert(label.to_string());
                }
                from = start + offset + 1;
            }
        }
        found
    }

    let source = tempfile::tempdir().unwrap();
    // The same credential in two files: one leak, and the bundle has to say so.
    let secret = "postgres://user:hunter2hunter2@db.internal/app";
    fs::write(
        source.path().join("settings.py"),
        format!("DATABASE_URL = \"{secret}\"\n"),
    )
    .unwrap();
    fs::write(
        source.path().join("worker.py"),
        format!("DATABASE_URL = \"{secret}\"\n"),
    )
    .unwrap();
    init_git_repo(source.path());

    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();
    let config = Config {
        redaction_labels: true,
        keep_staging_folder: true,
        ..Config::default()
    };
    let cancel = CancellationToken::new();
    let (tx, _rx) = homedeck_core::progress_channel();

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

    let dump = fs::read_to_string(&outcome.paths.text_dump)
        .expect("the text dump is part of every bundle");
    let scan = fs::read_to_string(outcome.paths.insights_dir.join("06_security_scan.json"))
        .expect("the scan report is part of every bundle");

    // Neither artifact may carry the value itself (invariant I3).
    assert!(!dump.contains("hunter2hunter2"));
    assert!(!scan.contains("hunter2hunter2"));

    let in_dump = labels_in(&dump);
    let in_scan = labels_in(&scan);
    assert!(
        !in_dump.is_empty(),
        "the dump should carry labels: {dump:.400}"
    );
    assert!(!in_scan.is_empty(), "the report should carry labels");

    // One credential, so one number — and the same number on both sides.
    assert_eq!(
        in_dump.len(),
        1,
        "two files, one credential, so one label: {in_dump:?}"
    );
    let dump_number: Vec<&str> = in_dump.iter().map(|label| label.as_str()).collect();
    let scan_number: Vec<&str> = in_scan.iter().map(|label| label.as_str()).collect();
    let suffix = |label: &str| label.rsplit(':').next().unwrap_or(label).to_string();
    assert_eq!(
        suffix(dump_number[0]),
        suffix(scan_number[0]),
        "the same credential is labelled differently in two artifacts: {in_dump:?} vs {in_scan:?}"
    );
}

/// No artifact in the bundle may carry a credential embedded in a `package.json` script.
///
/// Written as a sweep over *every* file rather than as three assertions about three
/// reports, because the defect it guards was precisely that: four reports extracted the
/// same thing, one redacted it and three did not. A per-report test would have passed on
/// the one that was right and never been written for the fifth report nobody has added
/// yet. This one covers reports that do not exist.
#[test]
fn no_bundle_artifact_carries_a_credential_from_a_package_json_script() {
    fn walk(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, found);
            } else {
                found.push(path);
            }
        }
    }

    const CREDENTIAL: &str = "npm_realvalue0123456789abcdef";

    let source = tempfile::tempdir().unwrap();
    fs::write(
        source.path().join("package.json"),
        format!(
            r#"{{"name":"demo","scripts":{{"deploy":"NPM_TOKEN={CREDENTIAL} npm publish","build":"vite build"}}}}"#
        ),
    )
    .unwrap();
    fs::write(source.path().join("main.js"), "console.log(1);\n").unwrap();
    init_git_repo(source.path());

    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();
    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();
    let config = Config {
        // Kept so the whole bundle can be swept before it is cleaned up.
        keep_staging_folder: true,
        ..Config::default()
    };
    let cancel = CancellationToken::new();
    let (tx, _rx) = homedeck_core::progress_channel();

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

    let mut files = Vec::new();
    walk(&outcome.paths.staging_dir, &mut files);
    assert!(files.len() > 10, "the sweep should see a real bundle");

    let mut leaked: Vec<String> = Vec::new();
    for file in &files {
        // The copied `package.json` itself is the source file, not an artifact: copied
        // sources are included verbatim and safe mode governs which ones (see the
        // README's own wording after this audit). Everything homedeck *writes* is in
        // scope here.
        if file.file_name().is_some_and(|name| name == "package.json") {
            continue;
        }
        if let Ok(text) = fs::read_to_string(file)
            && text.contains(CREDENTIAL)
        {
            leaked.push(file.display().to_string());
        }
    }

    assert!(
        leaked.is_empty(),
        "a package.json script credential reached {} artifact(s): {leaked:#?}",
        leaked.len()
    );

    // And the sweep is only meaningful if the scripts actually made it into the reports.
    let runbook = fs::read_to_string(outcome.paths.insights_dir.join("13_runbook.md"))
        .expect("the runbook is part of the catalogue");
    assert!(
        runbook.contains("deploy"),
        "the script should still be listed"
    );
}
