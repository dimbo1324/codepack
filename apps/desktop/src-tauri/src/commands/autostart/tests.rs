//! Every credential below is made up for these tests.

use super::*;

fn entry(name: &str, command: &str, location: &str) -> AutostartEntry {
    AutostartEntry {
        name: name.to_string(),
        command: command.to_string(),
        source: "registry_run".to_string(),
        scope: "user".to_string(),
        enabled: Some(true),
        location: location.to_string(),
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
    assert_eq!(json.as_object().unwrap().len(), 6);
}

#[test]
fn the_real_listing_comes_back_redacted_and_is_a_fixed_point() {
    // Redacting twice changes nothing, so what the command returns holds nothing the
    // redactor would still object to.
    let first = redacted(codepack_system::list_autostart().unwrap());
    assert_eq!(redacted(first.clone()), first);
}
