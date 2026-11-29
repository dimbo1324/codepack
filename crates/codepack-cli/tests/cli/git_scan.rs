//! `scan --staged`, `scan --history`, gating, SARIF, and the pre-commit hook `init`
//! installs.

use super::*;

#[test]
fn staged_scan_with_nothing_staged_exits_zero() {
    let sandbox = Sandbox::new();
    init_repository_with_commit(sandbox.project());

    let output = sandbox.run(&["scan", &sandbox.project().display().to_string(), "--staged"]);
    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    assert!(
        stdout(&output).contains("Nothing staged"),
        "an empty result must say why.\nstdout:\n{}",
        stdout(&output)
    );
}

#[test]
fn staged_scan_gates_the_commit_on_a_critical_finding() {
    let sandbox = Sandbox::new();
    let repository = init_repository_with_commit(sandbox.project());

    std::fs::write(
        sandbox.project().join(".env"),
        concat!("API_KEY=", "totally-fake-value-0002\n"),
    )
    .unwrap();
    stage(&repository, ".env");

    let output = sandbox.run(&[
        "scan",
        &sandbox.project().display().to_string(),
        "--staged",
        "--json",
    ]);
    assert_eq!(
        code(&output),
        3,
        "a credential file about to be committed must stop the commit.\nstdout:\n{}",
        stdout(&output)
    );
    assert_eq!(json(&output)["source"], "staged");
}

#[test]
fn staged_scan_reports_a_high_finding_without_gating_on_it() {
    // Honest coverage of the exit-code contract's edge, not an endorsement of it.
    // `secret_like_line` is `high`, and exit code 3 is reserved for `critical`
    // (`exit.rs`, fixed by ROADMAP §3), so a credential in a staged *script* is
    // reported but does not by itself fail the hook. Whether a pre-commit guard should
    // gate on `high` too is a real question, recorded in `open-questions.md` rather
    // than answered by quietly widening a frozen contract.
    let sandbox = Sandbox::new();
    let repository = init_repository_with_commit(sandbox.project());

    std::fs::write(
        sandbox.project().join("deploy.sh"),
        concat!("#!/bin/sh\nexport API_KEY=", "totally-fake-value-0004\n"),
    )
    .unwrap();
    stage(&repository, "deploy.sh");

    let output = sandbox.run(&[
        "scan",
        &sandbox.project().display().to_string(),
        "--staged",
        "--json",
    ]);
    let payload = json(&output);

    assert_eq!(code(&output), 0, "high alone does not gate today");
    assert_eq!(
        payload["summary"]["potential_secrets"],
        1,
        "but it is still reported, never hidden.\nstdout:\n{}",
        stdout(&output)
    );
    assert_eq!(payload["findings"][0]["severity"], "high");
}

#[test]
fn staged_scan_ignores_a_secret_that_was_never_staged() {
    // The property that makes this a pre-commit guard rather than a working-tree scan.
    let sandbox = Sandbox::new();
    init_repository_with_commit(sandbox.project());

    std::fs::write(
        sandbox.project().join("scratch.env"),
        concat!("API_KEY=", "totally-fake-value-0003\n"),
    )
    .unwrap();

    let output = sandbox.run(&["scan", &sandbox.project().display().to_string(), "--staged"]);
    assert_eq!(
        code(&output),
        0,
        "an unstaged file is not part of the commit being checked.\nstdout:\n{}",
        stdout(&output)
    );
}

#[test]
fn staged_scan_outside_a_repository_is_an_error_not_a_clean_result() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["scan", &sandbox.project().display().to_string(), "--staged"]);
    assert_eq!(
        code(&output),
        1,
        "answering `clean` outside a repository would be a lie.\nstderr:\n{}",
        stderr(&output)
    );
}

#[test]
fn a_history_scan_finds_a_credential_the_working_tree_no_longer_has() {
    let sandbox = Sandbox::new();
    let repository = init_repository_with_commit(sandbox.project());
    commit_then_delete(
        &repository,
        "settings.py",
        concat!(
            "AWS_SECRET_ACCESS_KEY = \"",
            "wJalrXUtnFEMIfake7MDENGbPxRfiCYKEY\"\n"
        ),
    );

    let plain = sandbox.run(&["--json", "scan", &sandbox.project().display().to_string()]);
    assert_eq!(
        json(&plain)["summary"]["potential_secrets"],
        0,
        "the working tree really is clean"
    );

    let output = sandbox.run(&[
        "--json",
        "scan",
        &sandbox.project().display().to_string(),
        "--history",
    ]);
    let report = json(&output);

    assert_eq!(report["source"], "history");
    assert!(
        report["summary"]["potential_secrets"].as_u64().unwrap() > 0,
        "the credential is still in the history:\n{report:#}"
    );
    let finding = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["kind"] == "potential_secret")
        .expect("a historical finding");
    assert!(finding["commit"].is_string(), "{finding:#}");
    assert!(
        finding["committed_at"].as_str().unwrap().ends_with(" UTC"),
        "{finding:#}"
    );
    assert!(report["history"]["commits_walked"].as_u64().unwrap() >= 2);
}

#[test]
fn a_history_scan_outside_a_repository_is_an_error_not_a_clean_result() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "scan",
        &sandbox.project().display().to_string(),
        "--history",
    ]);
    assert_eq!(code(&output), 1, "stderr:\n{}", stderr(&output));
}

#[test]
fn history_and_staged_cannot_be_asked_for_together() {
    // They answer different questions and would produce one report claiming to be both.
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "scan",
        &sandbox.project().display().to_string(),
        "--history",
        "--staged",
    ]);
    assert_eq!(code(&output), 2, "stderr:\n{}", stderr(&output));
}

#[test]
fn fail_on_raises_the_gate_without_changing_the_default() {
    let sandbox = Sandbox::new();
    // `high`, not `critical`: an assignment in a shell script.
    std::fs::write(
        sandbox.project().join("deploy.sh"),
        concat!("export API_KEY=\"", "abcdef1234567890\"\n"),
    )
    .unwrap();

    let default_run = sandbox.run(&["scan", &sandbox.project().display().to_string()]);
    assert_eq!(
        code(&default_run),
        0,
        "the published contract gates on critical only.\nstdout:\n{}",
        stdout(&default_run)
    );

    let raised = sandbox.run(&[
        "scan",
        &sandbox.project().display().to_string(),
        "--fail-on",
        "high",
    ]);
    assert_eq!(code(&raised), 3, "stdout:\n{}", stdout(&raised));
}

#[test]
fn an_unknown_fail_on_severity_is_a_usage_error_listing_the_valid_ones() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "scan",
        &sandbox.project().display().to_string(),
        "--fail-on",
        "catastrophic",
    ]);
    assert_eq!(code(&output), 2);
    assert!(stderr(&output).contains("critical"), "{}", stderr(&output));
}

#[test]
fn scan_writes_sarif_a_pipeline_can_upload() {
    let sandbox = Sandbox::new().with_secret();
    let sarif = sandbox.out().join("nested").join("codepack.sarif");

    let output = sandbox.run(&[
        "scan",
        &sandbox.project().display().to_string(),
        "--sarif",
        &sarif.display().to_string(),
    ]);
    assert_eq!(code(&output), 3, "stdout:\n{}", stdout(&output));

    let text = std::fs::read_to_string(&sarif).expect("the SARIF file was not written");
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["version"], "2.1.0");
    assert!(!parsed["runs"][0]["results"].as_array().unwrap().is_empty());
    assert!(
        !text.contains("totally-fake-value-0001"),
        "invariant I3: the value must not reach the SARIF file"
    );
}

#[test]
fn init_installs_a_hook_that_runs_the_staged_scan() {
    let sandbox = Sandbox::new();
    let repository = init_repository_with_commit(sandbox.project());

    let output = sandbox.run(&[
        "--json",
        "init",
        &sandbox.project().display().to_string(),
        "--hook",
    ]);
    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    let report = json(&output);
    assert_eq!(report["action"], "installed");

    let hook = repository.path().join("hooks").join("pre-commit");
    let body = std::fs::read_to_string(&hook).unwrap();
    assert!(body.contains("codepack scan --staged"));
}

#[test]
fn init_without_hook_says_what_it_expected_rather_than_doing_nothing() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["init", &sandbox.project().display().to_string()]);
    assert_eq!(code(&output), 1);
    assert!(stderr(&output).contains("--hook"), "{}", stderr(&output));
}

#[test]
fn init_refuses_to_replace_a_hook_it_did_not_write() {
    let sandbox = Sandbox::new();
    let repository = init_repository_with_commit(sandbox.project());
    let hooks = repository.path().join("hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("pre-commit"), "#!/bin/sh\nmake lint\n").unwrap();

    let output = sandbox.run(&["init", &sandbox.project().display().to_string(), "--hook"]);
    assert_eq!(code(&output), 1);
    assert!(
        std::fs::read_to_string(hooks.join("pre-commit"))
            .unwrap()
            .contains("make lint"),
        "someone else's hook was destroyed"
    );
}

#[test]
fn the_strict_hook_is_installed_and_says_so() {
    let sandbox = Sandbox::new();
    git2::Repository::init(sandbox.project()).unwrap();
    let project = sandbox.project().display().to_string();

    let output = sandbox.run(&["init", &project, "--hook", "--strict", "--json"]);
    assert_eq!(code(&output), 0, "stderr: {}", stderr(&output));

    let payload = json(&output);
    assert_eq!(payload["strict"], true);
    let hook = std::fs::read_to_string(payload["hook"].as_str().unwrap()).unwrap();
    assert!(hook.contains("exit 1"));
}

#[test]
fn the_default_hook_is_still_the_permissive_one() {
    let sandbox = Sandbox::new();
    git2::Repository::init(sandbox.project()).unwrap();
    let project = sandbox.project().display().to_string();

    let payload = json(&sandbox.run(&["init", &project, "--hook", "--json"]));
    assert_eq!(payload["strict"], false);
    let hook = std::fs::read_to_string(payload["hook"].as_str().unwrap()).unwrap();
    assert!(hook.contains("NOT checked"));
}
