//! `verify`, and the `.codepack-allow` allowlist.

use super::*;

#[test]
fn verify_reports_a_clean_bundle_as_clean() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "export",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
        "--json",
    ]);
    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));

    let bundle = json(&output)["result_path"].as_str().unwrap().to_string();
    let verified = sandbox.run(&["verify", &bundle, "--json"]);

    assert_eq!(
        code(&verified),
        0,
        "a bundle exported from a clean project must verify clean.\nstderr:\n{}",
        stderr(&verified)
    );
    let payload = json(&verified);
    assert_eq!(payload["command"], "verify");
    assert!(payload["scanned_files"].as_u64().unwrap() > 0);

    // The assertion the command's name actually promises. Written weakly at first (only
    // `critical == 0`), it passed while a real export produced two dozen findings from
    // codepack's own reports — the reason those are now classified separately.
    assert_eq!(
        payload["findings"].as_array().unwrap().len(),
        0,
        "a clean project's bundle must report no findings in its exported content.\nstdout:\n{}",
        stdout(&verified)
    );
    assert_eq!(payload["summary"]["total_findings"], 0);
    assert_eq!(payload["summary"]["critical"], 0);
}

#[test]
fn verify_finds_a_secret_that_reached_the_bundle() {
    // `full` safe mode keeps the `.env` the other modes would drop, so this produces the
    // situation `verify` exists to catch: a bundle that really does carry a credential.
    let sandbox = Sandbox::new().with_secret();
    let output = sandbox.run(&[
        "export",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
        "--safe-mode",
        "full",
        "--json",
    ]);
    let bundle = json(&output)["result_path"].as_str().unwrap().to_string();

    let verified = sandbox.run(&["verify", &bundle, "--json"]);
    assert_eq!(
        code(&verified),
        3,
        "a credential inside the bundle must gate a pipeline.\nstdout:\n{}",
        stdout(&verified)
    );
    assert!(json(&verified)["summary"]["critical"].as_u64().unwrap() > 0);
}

#[test]
fn verify_refuses_a_file_that_is_not_an_archive_instead_of_calling_it_clean() {
    let sandbox = Sandbox::new();
    let broken = sandbox.out().join("not-really.zip");
    std::fs::write(&broken, b"definitely not a zip").unwrap();

    let output = sandbox.run(&["verify", &broken.display().to_string()]);
    assert_eq!(
        code(&output),
        1,
        "an unreadable bundle must not read as clean.\nstdout:\n{}",
        stdout(&output)
    );
}

/// Audit 2026-09-07, Q-2: writing 7z is one-directional by owner decision — `verify`
/// (and `handoff`, and the desktop app) cannot read one back. This fails on the code as
/// it stood before the fix, where the same bundle produced a raw "invalid Zip archive"
/// with no indication of why.
#[test]
fn verify_names_the_reason_a_7z_bundle_cannot_be_reopened() {
    let sandbox = Sandbox::new();
    let exported = sandbox.run(&[
        "export",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
        "--archive-format",
        "7z",
        "--json",
    ]);
    assert_eq!(code(&exported), 0, "stderr:\n{}", stderr(&exported));
    let bundle = json(&exported)["result_path"].as_str().unwrap().to_string();
    assert!(bundle.ends_with(".7z"), "{bundle}");

    let verified = sandbox.run(&["verify", &bundle]);
    assert_eq!(code(&verified), 1);
    let message = stderr(&verified);
    assert!(message.contains("one-directional"), "{message}");
    assert!(message.contains("verify"), "{message}");
}

#[test]
fn verify_rejects_a_path_that_does_not_exist() {
    let sandbox = Sandbox::new();
    let missing = sandbox.out().join("no-such-bundle.zip");
    assert_eq!(
        code(&sandbox.run(&["verify", &missing.display().to_string()])),
        1
    );
}

#[test]
fn an_allowlisted_finding_is_suppressed_and_reported_as_suppressed() {
    let sandbox = Sandbox::new().with_secret();
    let first = sandbox.run(&["scan", &sandbox.project().display().to_string(), "--json"]);
    assert_eq!(code(&first), 3);

    let payload = json(&first);
    let findings = payload["findings"].as_array().unwrap();
    let fingerprint = findings[0]["fingerprint"].as_str().unwrap().to_string();
    let before = findings.len();

    std::fs::write(
        sandbox.project().join(".codepack-allow"),
        format!(
            "[[allow]]\nfingerprint = \"{fingerprint}\"\nreason = \"reviewed: sample fixture\"\n"
        ),
    )
    .unwrap();

    let second = sandbox.run(&["scan", &sandbox.project().display().to_string(), "--json"]);
    let payload = json(&second);

    assert_eq!(
        payload["findings"].as_array().unwrap().len(),
        before - 1,
        "the accepted finding should be gone from the list"
    );
    let suppressed = payload["suppressed"].as_array().unwrap();
    assert_eq!(
        suppressed.len(),
        1,
        "and counted as suppressed, not dropped"
    );
    assert_eq!(suppressed[0]["reason"], "reviewed: sample fixture");
    assert!(
        payload["allowlist"].is_string(),
        "the file must be named in the report"
    );
}

#[test]
fn a_malformed_allowlist_fails_the_run_rather_than_being_ignored() {
    let sandbox = Sandbox::new();
    std::fs::write(
        sandbox.project().join(".codepack-allow"),
        "[[allow]]\nfingerprint = \"not-a-fingerprint\"\nreason = \"typo\"\n",
    )
    .unwrap();

    let output = sandbox.run(&["scan", &sandbox.project().display().to_string()]);
    assert_eq!(
        code(&output),
        1,
        "a file that silently matches nothing would leave a reviewer misinformed.\nstderr:\n{}",
        stderr(&output)
    );
}
