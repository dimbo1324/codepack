//! Every credential below is made up for these tests.

use homedeck_engine::LogSink;

use super::*;

fn entry(name: &str, command: &str, location: &str) -> AutostartEntry {
    AutostartEntry {
        name: name.to_string(),
        command: command.to_string(),
        source: "registry_run".to_string(),
        scope: "user".to_string(),
        enabled: Some(true),
        location: location.to_string(),
        can_toggle: true,
        toggle_blocked: None,
        fingerprint: "00000000000000ff".to_string(),
    }
}

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

const SECRET_COMMANDS: &[(&str, &str)] = &[
    (
        r#""C:\Program Files\Agent\agent.exe" --token=ghp_abcdefghijklmnopqrstuvwxyz0123456789"#,
        "ghp_abcdefghijklmnopqrstuvwxyz0123456789",
    ),
    (r"C:\Tools\sync.exe --password hunter2fake", "hunter2fake"),
];

#[test]
fn the_command_withholds_secrets_in_every_field() {
    for &(command, secret) in SECRET_COMMANDS {
        let shown = redacted(vec![entry(
            "Agent",
            command,
            "/etc/xdg/autostart/PASSWORD=plainvalue99.desktop",
        )]);
        let json = serde_json::to_string(&shown).unwrap();
        for leaked in [secret, "plainvalue99"] {
            assert!(!json.contains(leaked), "{command}\n  became {json}");
        }
        assert!(shown[0].command.contains("<REDACTED>"), "{command}");
    }
}

#[test]
fn an_ordinary_entry_is_shown_unchanged() {
    let command = r"C:\Tools\updater.exe /background";
    let shown = redacted(vec![entry("Updater", command, RUN_KEY)]);
    assert_eq!(shown[0].name, "Updater");
    assert_eq!(shown[0].command, command);
    assert_eq!(shown[0].location, RUN_KEY);
}

#[test]
fn the_other_fields_pass_through_with_the_contract_names() {
    let shown = redacted(vec![entry("Updater", "app.exe", RUN_KEY)]);
    let json = serde_json::to_value(&shown[0]).unwrap();
    assert_eq!(json["source"], "registry_run");
    assert_eq!(json["scope"], "user");
    assert_eq!(json["enabled"], true);
    assert_eq!(json["can_toggle"], true);
    assert_eq!(json["toggle_blocked"], serde_json::Value::Null);
    assert_eq!(json["fingerprint"], "00000000000000ff");
    assert_eq!(json.as_object().unwrap().len(), 9);
}

#[test]
fn the_real_listing_comes_back_redacted_and_is_a_fixed_point() {
    // Redacting twice changes nothing, so what the command returns holds nothing the
    // redactor would still object to.
    let first = redacted(homedeck_system::list_autostart().unwrap());
    assert_eq!(redacted(first.clone()), first);
}

mod toggling {
    use std::path::Path;

    use homedeck_system::ToggleBlock;

    use super::*;

    fn reference() -> AutostartRef {
        AutostartRef {
            source: "registry_run".to_string(),
            scope: "user".to_string(),
            fingerprint: "00000000000000ff".to_string(),
        }
    }

    fn change(name: &str, enabled: bool, changed: bool) -> AutostartChange {
        AutostartChange {
            name: name.to_string(),
            source: "registry_run".to_string(),
            enabled,
            changed,
        }
    }

    fn log_text(directory: &Path) -> String {
        std::fs::read_dir(directory)
            .unwrap()
            .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
            .collect()
    }

    #[test]
    fn a_switch_is_reported_and_logged_without_secrets() {
        let directory = tempfile::tempdir().unwrap();
        let sink = LogSink::open(directory.path(), 1, 7, 10).ok();
        let report = toggle(
            &reference(),
            false,
            |_, enabled| Ok(change("Updater", enabled, true)),
            sink,
        )
        .unwrap();
        assert_eq!(
            report,
            AutostartToggleReport {
                name: "Updater".to_string(),
                enabled: false,
                changed: true
            }
        );
        let log = log_text(directory.path());
        assert!(
            log.contains(r#"autostart disable: source registry_run, name "Updater", outcome ok"#),
            "{log}"
        );
    }

    #[test]
    fn a_name_that_looks_like_a_secret_is_masked_in_the_report_and_the_log() {
        let directory = tempfile::tempdir().unwrap();
        let sink = LogSink::open(directory.path(), 1, 7, 10).ok();
        let secret = "PASSWORD=plainvalue99";
        let report = toggle(
            &reference(),
            true,
            |_, enabled| Ok(change(secret, enabled, false)),
            sink,
        )
        .unwrap();
        assert!(!report.name.contains("plainvalue99"));
        assert!(!report.changed);
        assert!(!log_text(directory.path()).contains("plainvalue99"));
    }

    #[test]
    fn a_refusal_carries_its_code_and_is_logged_as_a_warning() {
        let directory = tempfile::tempdir().unwrap();
        let sink = LogSink::open(directory.path(), 1, 7, 10).ok();
        let refusals = [
            (AutostartError::Elevated, "elevated"),
            (AutostartError::Changed, "changed"),
            (
                AutostartError::NotToggleable(ToggleBlock::MachineWide),
                "not_toggleable",
            ),
            (AutostartError::NotApplied, "not_applied"),
        ];
        for (error, code) in refusals {
            let failure = toggle(&reference(), false, |_, _| Err(error), None).unwrap_err();
            assert_eq!(failure.code, code);
        }
        let failure = toggle(
            &reference(),
            false,
            |_, _| Err(AutostartError::Elevated),
            sink,
        )
        .unwrap_err();
        assert_eq!(failure.code, "elevated");
        let log = log_text(directory.path());
        assert!(
            log.contains("autostart disable: source registry_run, outcome failed (elevated)"),
            "{log}"
        );
    }

    #[test]
    fn a_reference_from_the_frontend_has_exactly_three_fields() {
        let parsed: AutostartRef = serde_json::from_str(
            r#"{"source":"xdg_autostart","scope":"user","fingerprint":"0123456789abcdef"}"#,
        )
        .unwrap();
        assert_eq!(parsed.source, "xdg_autostart");
    }

    #[test]
    fn the_real_route_refuses_a_stale_reference() {
        let outcome = toggle(
            &reference(),
            false,
            |reference, enabled| homedeck_system::verify_autostart(reference)?.set_enabled(enabled),
            None,
        );
        let code = outcome.unwrap_err().code;
        assert!(["changed", "elevated"].contains(&code.as_str()), "{code}");
    }
}
