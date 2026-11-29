//! `verify`, and the `.homedeck-allow` allowlist.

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
    // homedeck's own reports — the reason those are now classified separately.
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

/// Exports in `format` and returns the bundle's path.
fn export_as(sandbox: &Sandbox, format: &str, safe_mode: &str) -> String {
    let exported = sandbox.run(&[
        "export",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
        "--archive-format",
        format,
        "--safe-mode",
        safe_mode,
        "--json",
    ]);
    let bundle = json(&exported)["result_path"].as_str().unwrap().to_string();
    assert!(bundle.ends_with(&format!(".{format}")), "{bundle}");
    bundle
}

/// The RAR cases need RARLAB's tool; without one the export itself is refused.
fn container_formats() -> Vec<&'static str> {
    let mut formats = vec!["7z"];
    if homedeck_archive::RarAvailability::detect().tool.is_some() {
        formats.push("rar");
    } else {
        eprintln!("skipping the rar cases: no RAR tool installed on this machine");
    }
    formats
}

/// Until 2026-11-29 a 7z or RAR bundle was refused here as write-only.
#[test]
fn verify_reads_7z_and_rar_bundles_as_it_reads_zip_ones() {
    for format in container_formats() {
        let sandbox = Sandbox::new();
        let bundle = export_as(&sandbox, format, "safe");

        let verified = sandbox.run(&["verify", &bundle, "--json"]);

        assert_eq!(code(&verified), 0, "{format}:\n{}", stderr(&verified));
        let payload = json(&verified);
        assert_eq!(payload["bundle_kind"], format);
        assert!(payload["scanned_files"].as_u64().unwrap() > 0);
        assert_eq!(payload["findings"].as_array().unwrap().len(), 0);
    }
}

#[test]
fn verify_finds_a_secret_inside_7z_and_rar_bundles() {
    for format in container_formats() {
        let sandbox = Sandbox::new().with_secret();
        let bundle = export_as(&sandbox, format, "full");

        let verified = sandbox.run(&["verify", &bundle, "--json"]);

        assert_eq!(code(&verified), 3, "{format}:\n{}", stdout(&verified));
    }
}

#[test]
fn verify_refuses_a_damaged_7z_or_rar_instead_of_calling_it_clean() {
    for name in ["broken.7z", "broken.rar"] {
        let sandbox = Sandbox::new();
        let broken = sandbox.out().join(name);
        std::fs::write(&broken, b"definitely not an archive, though long enough").unwrap();

        let output = sandbox.run(&["verify", &broken.display().to_string()]);

        assert_eq!(code(&output), 1, "{name}:\n{}", stdout(&output));
        assert!(!stderr(&output).is_empty());
    }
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
        sandbox.project().join(".homedeck-allow"),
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
        sandbox.project().join(".homedeck-allow"),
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
