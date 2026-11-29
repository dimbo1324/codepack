use std::path::Path;

use super::lines::bundle_lines;
use super::open::{MAX_BUNDLE_DEPTH, collect_files};
use super::*;

fn finding_at(file: &str, line: Option<usize>) -> codepack_security::Finding {
    codepack_security::Finding {
        kind: FindingKind::PotentialSecret,
        severity: "high".to_string(),
        confidence: "medium".to_string(),
        file: file.to_string(),
        line,
        rule: "test".to_string(),
        message: "test".to_string(),
    }
}

/// Several findings in one file, and one in a file that is not there. The map has to
/// answer each of them from a single forward pass, and the missing file must simply
/// be absent — a finding whose line cannot be read counts as content, which is the
/// safe direction.
#[test]
fn every_wanted_line_is_answered_from_one_pass_over_each_file() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "a.txt", "one\ntwo\nthree\nfour\n");

    let findings = [
        finding_at("a.txt", Some(3)),
        finding_at("a.txt", Some(1)),
        finding_at("a.txt", Some(4)),
        finding_at("gone.txt", Some(2)),
        // A finding with no line at all contributes nothing to read.
        finding_at("a.txt", None),
    ];

    let lines = bundle_lines(dir.path(), findings.iter());

    assert_eq!(lines.get(&("a.txt".to_string(), 1)).unwrap(), "one");
    assert_eq!(lines.get(&("a.txt".to_string(), 3)).unwrap(), "three");
    assert_eq!(lines.get(&("a.txt".to_string(), 4)).unwrap(), "four");
    assert!(!lines.contains_key(&("gone.txt".to_string(), 2)));
    assert_eq!(lines.len(), 3);
}

/// A line number past the end of the file yields nothing rather than a wrong line.
#[test]
fn a_line_past_the_end_of_a_file_is_absent_rather_than_wrong() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "short.txt", "only one line\n");

    let findings = [finding_at("short.txt", Some(9))];
    let lines = bundle_lines(dir.path(), findings.iter());

    assert!(lines.is_empty());
}

/// Findings name paths with backslashes and a leading `.\`; the reader has to
/// normalise them the same way the rest of this module does.
#[test]
fn a_windows_spelled_finding_path_still_resolves() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "src/deep/a.txt", "target line\n");

    let findings = [finding_at(r".\src\deep\a.txt", Some(1))];
    let lines = bundle_lines(dir.path(), findings.iter());

    assert_eq!(
        lines.get(&(r".\src\deep\a.txt".to_string(), 1)).unwrap(),
        "target line"
    );
}

/// A tree deeper than the ceiling is walked without dying, and the report says the
/// check was incomplete. Silence here would be the worst outcome available: a clean
/// verdict over a bundle that was only partly read.
#[test]
fn a_tree_deeper_than_the_ceiling_truncates_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let mut deep = dir.path().to_path_buf();
    for _ in 0..(MAX_BUNDLE_DEPTH + 10) {
        deep.push("a");
    }
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("buried.txt"), "AWS_KEY = 'x'\n").unwrap();
    std::fs::write(dir.path().join("shallow.txt"), "hello\n").unwrap();

    let (files, truncated) = collect_files(dir.path()).expect("the walk must not die");

    assert!(truncated, "the ceiling was reached and must be reported");
    assert!(files.iter().any(|path| path.ends_with("shallow.txt")));
    assert!(
        !files.iter().any(|path| path.ends_with("buried.txt")),
        "anything past the ceiling was not read, and the flag is what says so"
    );
}

#[test]
fn an_ordinary_tree_is_not_reported_as_truncated() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("reports/insights")).unwrap();
    std::fs::write(dir.path().join("reports/insights/a.json"), "{}").unwrap();

    let (files, truncated) = collect_files(dir.path()).expect("walks");
    assert!(!truncated);
    assert_eq!(files.len(), 1);
}

fn write(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, contents).unwrap();
}

#[test]
fn a_clean_directory_bundle_reports_nothing() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "src/main.rs", "fn main() {}\n");
    write(dir.path(), "README.md", "# Demo\n");

    let report = build(dir.path(), None).unwrap();
    assert_eq!(report.bundle_kind, "directory");
    assert_eq!(report.scanned_files, 2);
    assert!(report.findings.is_empty());
    assert_eq!(report.summary.critical, 0);
}

#[test]
fn a_planted_secret_inside_a_directory_bundle_is_found() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "config.env",
        "API_KEY=zZ9xQ7vLwPmR3sT8uAbCdEfGhIj\n",
    );

    let report = build(dir.path(), None).unwrap();
    assert!(
        !report.findings.is_empty(),
        "a secret in the bundle must be reported"
    );
    assert!(report.findings.iter().all(|f| !f.fingerprint.is_empty()));
}

#[test]
fn a_missing_path_is_an_error_rather_than_an_empty_clean_result() {
    let dir = tempfile::tempdir().unwrap();
    let error = build(&dir.path().join("nope.zip"), None).unwrap_err();
    assert!(
        error.to_string().contains("not a file or a directory"),
        "unhelpful message: {error}"
    );
}

#[test]
fn a_file_that_is_not_a_zip_is_an_error_not_a_clean_result() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bundle.zip");
    std::fs::write(&path, b"this is not a zip archive").unwrap();

    // A corrupt archive must never read as "clean": that is the one wrong answer
    // this command can give, because it is the answer a user acts on.
    assert!(build(&path, None).is_err());
}

#[test]
fn nested_files_are_reported_relative_to_the_bundle_root() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "reports/deep/thing.env",
        "SECRET=aB3xY7qL9mN2pR5tV8wZ\n",
    );

    let report = build(dir.path(), None).unwrap();
    let files: Vec<&str> = report.findings.iter().map(|f| f.file.as_str()).collect();
    assert!(
        files.iter().any(|file| file.contains("thing.env")),
        "expected a bundle-relative path, got {files:?}"
    );
    assert!(
        files
            .iter()
            .all(|file| !file.contains(dir.path().to_str().unwrap())),
        "paths must not leak the checking machine's layout: {files:?}"
    );
}

#[test]
fn an_already_redacted_bundle_line_is_not_reported_as_a_secret() {
    // The marker exists because the secret was removed; reporting it says the
    // opposite of the truth about the one place there provably is no secret.
    // A labelled bundle spells them with a suffix; `verify` must read those as
    // redaction having worked, not as a leftover value.
    assert!(is_not_credential_shaped("API_KEY=<REDACTED:s1>"));
    assert!(is_not_credential_shaped("  token: <REDACTED_SECRET:s12>,"));
    assert!(is_not_credential_shaped("<REDACTED_SECRET_LINE>"));
    assert!(is_not_credential_shaped("- Secret redaction: <REDACTED>"));
    assert!(is_not_credential_shaped("API_KEY=<REDACTED>"));
    assert!(is_not_credential_shaped("  token: <REDACTED_SECRET>,"));
}

#[test]
fn codepack_s_own_report_header_prose_is_not_reported_as_a_secret() {
    // Verbatim from `reports/02_git.txt`: codepack's own boilerplate trips its own
    // keyword cascade on the word `Secret` while holding no value whatsoever.
    assert!(is_not_credential_shaped(
        "Secret redaction is applied to command output."
    ));
}

#[test]
fn a_bundle_line_where_redaction_failed_is_still_reported() {
    // The property that keeps the dismissal narrow: a raw value next to a marker
    // survives stripping, so the finding stands.
    assert!(!is_not_credential_shaped(
        "API_KEY=<REDACTED> BACKUP_KEY=zZ9xQ7vLwPmR3sT8uAbCdEfGhIj"
    ));
    assert!(!is_not_credential_shaped(
        "<REDACTED_SECRET_LINE> AKIAIOSFODNN7EXAMPLE"
    ));
}

#[test]
fn a_bundle_line_carrying_a_raw_credential_is_never_dismissed() {
    assert!(!is_not_credential_shaped(
        "API_KEY=zZ9xQ7vLwPmR3sT8uAbCdEfGhIj"
    ));
    assert!(is_not_credential_shaped("nothing interesting here"));
}

#[test]
fn a_leaked_secret_in_the_text_dump_still_counts_towards_the_verdict() {
    // The case the raw-line check must never dismiss: `03_text_dump.txt` is written
    // by codepack, but it carries the project's own bytes, so a redaction failure
    // there is a genuine leak and has to reach the verdict.
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "reports/03_text_dump.txt",
        "API_KEY=zZ9xQ7vLwPmR3sT8uAbCdEfGhIj\n",
    );

    let report = build(dir.path(), None).unwrap();
    assert!(
        !report.findings.is_empty(),
        "an unredacted secret in the text dump is a real leak"
    );
}

#[test]
fn an_already_redacted_text_dump_does_not_count_towards_the_verdict() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "reports/03_text_dump.txt",
        "API_KEY=<REDACTED_SECRET_LINE>\n",
    );

    let report = build(dir.path(), None).unwrap();
    assert!(
        report.findings.is_empty(),
        "redaction having worked is not a finding, got {:?}",
        report.findings
    );
}

#[test]
fn codepack_s_own_reports_are_classified_as_generated() {
    for path in [
        r".\reports\insights\06_security_scan.txt",
        "reports/insights/16_key_files_report.md",
        r".\manifest.json",
        "PROJECT_PROFILE.json",
        r".\INDEX.md",
        "reports/01_structure.txt",
    ] {
        assert!(
            is_generated_artifact(path),
            "{path} should not count towards the verdict"
        );
    }
}

#[test]
fn the_text_dump_and_git_report_stay_content_because_project_bytes_land_there() {
    // The two files codepack writes that carry the source project's own content. A
    // redaction failure surfaces here, so classifying them as generated would blind
    // the check exactly where it matters.
    assert!(!is_generated_artifact(r".\reports\03_text_dump.txt"));
    assert!(!is_generated_artifact("reports/02_git.txt"));
}

#[test]
fn exported_project_files_are_content_even_under_a_reports_like_name() {
    assert!(!is_generated_artifact(r".\demo\src\main.rs"));
    assert!(!is_generated_artifact(r".\demo\reports\insights\thing.rs"));
    assert!(!is_generated_artifact("some-project/manifest.json"));
}

#[test]
fn a_finding_in_a_generated_report_does_not_drive_the_verdict() {
    let dir = tempfile::tempdir().unwrap();
    // Exactly the shape that made every clean bundle read as dirty: the scanner's
    // own placeholder text, sitting inside the scanner's own report.
    write(
        dir.path(),
        "reports/insights/06_security_scan.txt",
        "  [high] a.rs:1 (secret_like_line) — API_KEY=<REDACTED_SECRET_LINE>\n",
    );
    write(dir.path(), "demo/src/main.rs", "fn main() {}\n");

    let report = build(dir.path(), None).unwrap();

    assert!(
        report.findings.is_empty(),
        "verdict must come from exported content only, got {:?}",
        report.findings
    );
    assert_eq!(report.summary.total_findings, 0);
    assert!(
        !report.generated_findings.is_empty(),
        "but the finding must still be reported, not dropped"
    );
}

#[test]
fn the_allowlist_suppresses_a_reviewed_finding_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "config.env",
        "API_KEY=zZ9xQ7vLwPmR3sT8uAbCdEfGhIj\n",
    );

    let before = build(dir.path(), None).unwrap();
    assert!(!before.findings.is_empty());
    let print = before.findings[0].fingerprint.clone();

    let project = tempfile::tempdir().unwrap();
    std::fs::write(
        project.path().join(codepack_core::ALLOWLIST_FILE_NAME),
        format!("[[allow]]\nfingerprint = \"{print}\"\nreason = \"sample bundle\"\n"),
    )
    .unwrap();

    let after = build(dir.path(), Some(project.path())).unwrap();
    assert_eq!(after.suppressed.len(), 1);
    assert_eq!(after.suppressed[0].reason, "sample bundle");
    assert!(after.findings.iter().all(|f| f.fingerprint != print));
    assert!(after.allowlist.is_some());
}
