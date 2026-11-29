//! `handoff`, `ask` and `key`.

use super::*;

#[test]
fn handoff_writes_the_briefing_and_prints_the_command_without_sending_anything() {
    let sandbox = Sandbox::new();
    let bundle = sandbox.out().join("bundle");
    std::fs::create_dir_all(bundle.join("AI_CONTEXT")).unwrap();

    let output = sandbox.run(&[
        "--json",
        "handoff",
        &bundle.display().to_string(),
        "--agent",
        "claude-code",
        "--question",
        "review the export pipeline",
    ]);
    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));

    let report = json(&output);
    assert_eq!(report["command"], "claude");
    assert_eq!(report["extracted"], false);
    let briefing = std::fs::read_to_string(report["handoff_file"].as_str().unwrap()).unwrap();
    assert!(briefing.contains("review the export pipeline"));
}

#[test]
fn ask_dry_run_describes_the_send_without_sending_or_reading_a_key() {
    // The point of `--dry-run`: it works with the integration switched off, because it
    // is not a send. If this ever needed a key or a network call to answer, the flag
    // would be useless for the thing people want it for — looking first.
    let sandbox = Sandbox::new();
    let bundle = bundle_with_context(&sandbox, "dry", Some(r#"{"findings":[]}"#));

    let output = sandbox.run(&["--json", "ask", &bundle, "--dry-run"]);
    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));

    let report = json(&output);
    assert_eq!(report["command"], "ask");
    assert_eq!(report["dry_run"], true);
    assert_eq!(report["provider"], "anthropic");
    assert_eq!(report["context_files"], 1);
    assert_eq!(report["critical_findings"], 0);
    assert!(
        report.get("answer").is_none(),
        "a dry run must not carry an answer: {report}"
    );
}

#[test]
fn ask_is_refused_by_default_because_the_integration_is_switched_off() {
    // The guarantee behind invariant I1 on a fresh installation: the door exists and is
    // shut. Nothing here can reach the network, and the refusal says why rather than
    // failing obscurely.
    let sandbox = Sandbox::new();
    let bundle = bundle_with_context(&sandbox, "off", Some(r#"{"findings":[]}"#));

    let output = sandbox.run(&["--json", "ask", &bundle]);
    assert_eq!(code(&output), 1, "stderr:\n{}", stderr(&output));

    let report = json(&output);
    assert!(
        report["refused"]
            .as_str()
            .unwrap_or_default()
            .contains("switched off"),
        "{report}"
    );
    assert!(report.get("answer").is_none(), "{report}");
}

#[test]
fn ask_on_a_bundle_with_critical_findings_exits_three_and_sends_nothing() {
    // Code 3 is "the command worked and found critical secrets", which is exactly this
    // situation — and the send is refused before a key is read, so the credential store
    // does not even observe the attempt.
    let sandbox = Sandbox::new();
    sandbox.enable_api_path();
    let bundle = bundle_with_context(
        &sandbox,
        "critical",
        Some(r#"{"findings":[{"severity":"critical"},{"severity":"low"}]}"#),
    );

    let output = sandbox.run(&["--json", "ask", &bundle]);
    assert_eq!(code(&output), 3, "stderr:\n{}", stderr(&output));

    let report = json(&output);
    assert_eq!(report["critical_findings"], 1);
    assert!(
        report["refused"]
            .as_str()
            .unwrap_or_default()
            .contains("critical"),
        "{report}"
    );
    assert!(report.get("answer").is_none(), "{report}");
}

#[test]
fn ask_reports_an_unscanned_bundle_as_unverified_rather_than_as_clean() {
    // `null`, not `0`. A consumer that saw zero would treat a bundle nothing has checked
    // as one that came back clean, which is the single most useful lie this report could
    // tell.
    let sandbox = Sandbox::new();
    let bundle = bundle_with_context(&sandbox, "unscanned", None);

    let output = sandbox.run(&["--json", "ask", &bundle, "--dry-run"]);
    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    assert!(json(&output)["critical_findings"].is_null());

    let human = sandbox.run(&["ask", &bundle, "--dry-run"]);
    assert!(
        stdout(&human).contains("not verified"),
        "{}",
        stdout(&human)
    );
}

#[test]
fn ask_names_the_available_providers_when_asked_for_one_that_does_not_exist() {
    let sandbox = Sandbox::new();
    let bundle = bundle_with_context(&sandbox, "unknown-provider", None);

    let output = sandbox.run(&["ask", &bundle, "--provider", "not-a-vendor", "--dry-run"]);
    assert_eq!(code(&output), 1);
    assert!(stderr(&output).contains("anthropic"), "{}", stderr(&output));
}

#[test]
fn key_status_says_whether_a_key_is_there_and_never_prints_one() {
    // Read-only, and safe in a headless container: `has_key` reports a credential store
    // it cannot reach as "no key", because a store that does not work cannot hold one.
    let sandbox = Sandbox::new();

    let output = sandbox.run(&["--json", "key", "status"]);
    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));

    let report = json(&output);
    assert_eq!(report["action"], "status");
    assert_eq!(report["provider"], "anthropic");
    assert!(report["stored"].is_boolean());
    let keys: Vec<&str> = report
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert!(
        !keys.iter().any(|key| key.contains("key") && *key != "key"),
        "no field may carry the credential: {keys:?}"
    );
}

#[test]
fn key_set_refuses_an_empty_stdin_rather_than_storing_nothing() {
    // Storing an empty string would make `status` report a key that cannot work.
    let sandbox = Sandbox::new();
    let output = sandbox.run_with_stdin(&["key", "set"], "\n");
    assert_eq!(code(&output), 1);
    assert!(stderr(&output).contains("stdin"), "{}", stderr(&output));
}

#[test]
fn handoff_names_the_available_agents_when_asked_for_one_that_does_not_exist() {
    let sandbox = Sandbox::new();
    let bundle = sandbox.out().join("bundle");
    std::fs::create_dir_all(&bundle).unwrap();

    let output = sandbox.run(&[
        "handoff",
        &bundle.display().to_string(),
        "--agent",
        "gpt-typo",
    ]);
    assert_eq!(code(&output), 1);
    assert!(
        stderr(&output).contains("claude-code"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn an_exported_bundle_can_be_handed_to_an_agent_end_to_end() {
    // The realistic path: export, then point an agent at what came out. A `.zip` has to
    // be unpacked first, because an agent cannot read a project inside an archive.
    let sandbox = Sandbox::new();
    let export = sandbox.run(&[
        "--json",
        "export",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
    ]);
    assert_eq!(code(&export), 0, "stderr:\n{}", stderr(&export));
    let archive = json(&export)["result_path"].as_str().unwrap().to_string();

    let output = sandbox.run(&["--json", "handoff", &archive]);
    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));

    let report = json(&output);
    assert_eq!(report["extracted"], true);
    let briefing = std::fs::read_to_string(report["handoff_file"].as_str().unwrap()).unwrap();
    assert!(briefing.contains("partial by design"));
}
