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

/// A command line, and the part of it that must not survive.
const SECRET_COMMANDS: &[(&str, &str)] = &[
    (
        r#""C:\Program Files\Agent\agent.exe" --token=ghp_abcdefghijklmnopqrstuvwxyz0123456789"#,
        "ghp_abcdefghijklmnopqrstuvwxyz0123456789",
    ),
    (r"C:\Tools\sync.exe --password hunter2fake", "hunter2fake"),
    (r"C:\Tools\sync.exe -Password hunter2fake", "hunter2fake"),
    (r"C:\Tools\sync.exe --password = hunter2fake", "hunter2fake"),
    (r#"app.exe --pwd="my secret words""#, "words"),
    (r#"app.exe --password="open sesame now""#, "sesame"),
    (r#"app.exe password: "open sesame now""#, "sesame"),
    (r"C:\Tools\mount.exe /pwd:S3cretValue!", "S3cretValue"),
    (r"C:\Tools\mount.exe /password S3cretValue!", "S3cretValue"),
    ("env API_KEY=abc123def456 /usr/bin/thing", "abc123def456"),
    ("NPM_TOKEN=abc123def456 /usr/bin/thing", "abc123def456"),
    ("/usr/bin/env MYSQL_PWD=abc123def456 backup", "abc123def456"),
    (
        "syncd --url https://alice:p4ssw0rdfake@example.invalid/path",
        "p4ssw0rdfake",
    ),
    (
        "syncd --url https://accesstokenvalue@example.invalid/path",
        "accesstokenvalue",
    ),
    ("syncd --proxy admin:hunter2fake@proxy:8080", "hunter2fake"),
    (
        r#"app.exe -H "Authorization: Bearer abcdefghijklmnopqrstuvwxyz123456""#,
        "abcdefghijklmnopqrstuvwxyz123456",
    ),
    (
        r#"app.exe -H "Authorization: Basic dXNlcjpwYXNzd29yZA==""#,
        "dXNlcjpwYXNzd29yZA",
    ),
    (
        r#"cmd.exe /c "tool.exe --secret topsecretvalue""#,
        "topsecretvalue",
    ),
    (
        r#"cmd.exe /c "tool.exe --user bob --api-key plainvalue99""#,
        "plainvalue99",
    ),
    ("app --api-key AKIAIOSFODNN7EXAMPLE", "AKIAIOSFODNN7EXAMPLE"),
    ("app AKIAIOSFODNN7EXAMPLE --quiet", "AKIAIOSFODNN7EXAMPLE"),
    (
        r#"db.exe "Server=db;User Id=sa;Password=Passw0rd!;""#,
        "Passw0rd",
    ),
    (r"db.exe Server=db;Pwd=Passw0rd!", "Passw0rd"),
    (
        r#"app.exe --config {"auth":"plainvalue99"}"#,
        "plainvalue99",
    ),
    (
        "app.exe https://example.invalid/hook?access_token=plainvalue99&x=1",
        "plainvalue99",
    ),
    (
        "app.exe zQ8mK2pXvL9wR4tY7bN1cJ6hF3sD0aE5gU8iO2kM",
        "zQ8mK2pXvL9wR4tY7bN1cJ6hF3sD0aE5gU8iO2kM",
    ),
    (
        "app.exe --session=9f86d081884c7d659a2feaa0c55ad015a3bf4f1b",
        "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b",
    ),
    (
        "powershell.exe -NoProfile -EncodedCommand VwByAGkAdABlAC0ASABvAHMAdAAgACIAaABpACIA",
        "VwByAGkAdABlAC0ASABvAHMAdAAgACIAaABpACIA",
    ),
    ("powershell.exe -enc aGk=", "aGk="),
];

#[test]
fn no_secret_shaped_argument_survives_in_any_field() {
    for &(command, secret) in SECRET_COMMANDS {
        let shown = redacted(vec![entry("Agent", command, RUN_KEY)]);
        let json = serde_json::to_string(&shown).unwrap();
        assert!(!json.contains(secret), "{command}\n  became {json}");
        assert!(shown[0].command.contains("<REDACTED>"), "{command}");
        assert_eq!(shown[0].location, RUN_KEY);
    }
}

#[test]
fn a_redacted_command_still_says_which_program_starts() {
    let cases = [
        (
            r#""C:\Program Files\Agent\agent.exe" --token abc"#,
            r#""C:\Program Files\Agent\agent.exe" <REDACTED>"#,
        ),
        (
            r"C:\Program Files\Agent\agent.exe --token abc",
            r"C:\Program Files\Agent\agent.exe <REDACTED>",
        ),
        ("/usr/bin/syncd --password abc", "/usr/bin/syncd <REDACTED>"),
        // The program itself carries the secret, so nothing of the line is kept.
        ("API_TOKEN=abc /usr/bin/syncd", "<REDACTED>"),
        (r#""unterminated --password abc"#, "<REDACTED>"),
    ];
    for (command, expected) in cases {
        let shown = redacted(vec![entry("Agent", command, RUN_KEY)]);
        assert_eq!(shown[0].command, expected, "{command}");
    }
}

#[test]
fn ordinary_autostart_commands_are_shown_unchanged() {
    let commands = [
        r#""C:\Program Files\Microsoft OneDrive\OneDrive.exe" /background"#,
        r#""C:\Users\someone\AppData\Local\Discord\Update.exe" --processStart Discord.exe"#,
        r"%SystemRoot%\system32\SecurityHealthSystray.exe",
        r"C:\Windows\System32\rundll32.exe C:\Windows\System32\shell32.dll,Control_RunDLL",
        r#""C:\Program Files\Vendor\updater.exe" --id={8A69D345-D564-463c-AFF1-A69D9E530F96}"#,
        r#""C:\Program Files\Browser\browser.exe" --no-startup-window /prefetch:5"#,
        "/usr/bin/gnome-keyring-daemon --start --components=secrets",
        "/usr/libexec/polkit-gnome-authentication-agent-1",
        "java -Dfile.encoding=UTF-8 -jar /opt/app/app.jar -minimized",
        "git sync git@example.invalid:team/repo.git",
        r"C:\Users\John Smith\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup\Notes.lnk",
        "",
    ];
    for command in commands {
        let shown = redacted(vec![entry("Updater", command, RUN_KEY)]);
        assert_eq!(shown[0].command, command);
        assert_eq!(shown[0].name, "Updater");
    }
}

#[test]
fn a_secret_in_a_name_or_a_location_is_withheld() {
    let shown = redacted(vec![
        entry(
            "ghp_abcdefghijklmnopqrstuvwxyz0123456789",
            "app.exe",
            "/etc/xdg/autostart/PASSWORD=plainvalue99.desktop",
        ),
        entry(
            "Sync",
            "app.exe",
            "/home/u/.config/autostart/zQ8mK2pXvL9wR4tY7bN1cJ6hF3sD0aE5gU8iO2kM.desktop",
        ),
    ]);
    let json = serde_json::to_string(&shown).unwrap();
    for secret in [
        "ghp_abcdefghijklmnopqrstuvwxyz0123456789",
        "plainvalue99",
        "zQ8mK2pXvL9wR4tY7bN1cJ6hF3sD0aE5gU8iO2kM",
    ] {
        assert!(!json.contains(secret), "{secret}: {json}");
    }
    assert_eq!(shown[1].name, "Sync");
    assert_eq!(shown[1].command, "app.exe");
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
