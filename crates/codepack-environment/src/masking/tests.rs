//! Every secret here is invented, and the provider-shaped ones are assembled at run time
//! so that no file in this repository contains a string a scanner would flag as a key.

use super::*;

fn fake_provider_token() -> String {
    ["gh", "p_", "R7kQ2mXv9LpW4tYz8NbC1dHfJ6sA3eUgT5oi"].concat()
}

fn assert_masked(name: &str, value: &str) {
    let shown = variable(name, value);
    assert!(shown.masked, "{name} was shown: {value}");
    assert_eq!(shown.value, MASK, "{name}");
}

fn assert_shown(name: &str, value: &str) {
    let shown = variable(name, value);
    assert!(!shown.masked, "{name} was masked: {value}");
    assert_eq!(shown.value, value, "{name}");
}

#[test]
fn a_secret_name_masks_even_the_dullest_value() {
    for name in [
        "API_KEY",
        "api-key",
        "ApiKey",
        "APPKEY",
        "SIGNING_KEYS",
        "AWS_ACCESS_KEY_ID",
        "AWS_SECRET_ACCESS_KEY",
        "AWS_SESSION_TOKEN",
        "NPM_TOKEN",
        "NPM_CONFIG__AUTH",
        "GITHUB_PAT",
        "PGPASSWORD",
        "MYSQL_PWD",
        "SSHPASS",
        "DB_PASS",
        "GPG_PASSPHRASE",
        "CLIENT_SECRET",
        "AZURE_CREDENTIALS",
        "GOOGLE_APPLICATION_CREDENTIALS",
        "SENTRY_DSN",
        "SESSION_COOKIE",
        "SLACK_WEBHOOK_URL",
        "DATABASE_URL",
        "SQLCONNSTR_MAIN",
        "ConnectionStrings__Default_ConnectionString",
        "PRIVATE_KEY",
        "PASSWORD_SALT",
    ] {
        assert_masked(name, "plain");
    }
}

#[test]
fn a_secret_value_is_masked_under_an_innocent_name() {
    let provider = fake_provider_token();
    let aws_id = ["AK", "IAQ7ZR2MXV9LPW4TYZ"].concat();
    let jwt = [
        "eyJhbGciOiJIUzI1NiJ9",
        "eyJzdWIiOiIxMjM0NTY3ODkwIn0",
        "dBjftJeZ4CVPmB92K27uhbUJU1p1r",
    ]
    .join(".");
    let pem = ["-----BEGIN RSA ", "PRIVATE KEY-----\nMIIEow"].concat();
    let telegram = ["123456789:", "AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsawQ"].concat();
    let values = [
        provider.clone(),
        format!("prefix {provider} suffix"),
        format!("/opt/{provider}/bin"),
        aws_id,
        jwt,
        pem,
        telegram,
        "Kq7mZ2xVb9Lp/W4tYz8Nc1Rd+Hf6Js3Ae5Ug0TiOn".to_string(),
        "/q7mZ2xVb9LpW4tYz+Nc1RdHf6Js3Ae5Ug0TiOnB".to_string(),
        "/Kq7mZ2xVb9LpW4tYz8Nc1RdHf6Js3Ae5Ug0T/ab".to_string(),
        "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b".to_string(),
        "3b241101-e2bb-4255-8caf-4136c566a962".to_string(),
        "q7mz2xvb9lpw4tyz8nc1rdhf6js3".to_string(),
        "Zx3-Kq9_mP2vL7wR4tY8-nB1cJ6".to_string(),
        "postgres://admin:hunter2zz@db.internal:5432/app".to_string(),
        "https://deploytoken@git.example.test/repo.git".to_string(),
        "https://u:pa/ss@host.test".to_string(),
        "proxyuser:hunter2zz@proxy.corp.test:8080".to_string(),
        "Server=db;Database=app;User Id=sa;Pwd=hunter2zz;".to_string(),
        "Server=db;Password=hunter2zz".to_string(),
        "DefaultEndpointsProtocol=https;AccountKey=abc123".to_string(),
        "https://host.test/cb?access_token=hunter2zz&x=1".to_string(),
        "https://hooks.example.test/services/T01/B02/q7mZ2xVb9LpW4tYz8Nc1RdHf".to_string(),
        "-Xmx1g -Djavax.net.ssl.keyStorePassword=hunter2zz".to_string(),
        "--max-time 5 --password hunter2zz".to_string(),
        "{\"auths\":{\"r.test\":{\"auth\":\"aHVudGVyMg\"}}}".to_string(),
        "{\"password\": \"hunter2zz\"}".to_string(),
        "Authorization: Bearer abcdefgh12345678".to_string(),
        "token: hunter2zz".to_string(),
    ];

    for value in &values {
        assert_masked("HARMLESS_SETTING", value);
    }
}

#[test]
fn ordinary_variables_stay_readable() {
    for (name, value) in [
        ("OS", "Windows_NT"),
        ("PATHEXT", ".COM;.EXE;.BAT;.CMD"),
        (
            "Path",
            r"C:\Windows\system32;C:\Program Files\Git\cmd;C:\Users\dev\.cargo\bin",
        ),
        (
            "PATH",
            "/usr/local/bin:/usr/bin:/opt/homebrew/opt/node@18/bin:/home/dev/.cargo/bin",
        ),
        (
            "PATH",
            r"C:\Users\dev\AppData\Local\Microsoft\WinGet\Packages\BurntSushi.ripgrep.MSVC_Microsoft.Winget.Source_8wekyb3d8bbwe\ripgrep-14.1.0-x86_64-pc-windows-msvc",
        ),
        (
            "TMPDIR",
            "/var/folders/zz/zyxvpxvq6csfxvn_n0000000000000/T/",
        ),
        ("TEMP", r"C:\Users\dev\AppData\Local\Temp"),
        ("PWD", "/home/dev/work"),
        ("OLDPWD", "/home/dev"),
        ("HOME", "/home/dev"),
        ("LANG", "en_US.UTF-8"),
        ("TERM", "xterm-256color"),
        ("RUSTUP_TOOLCHAIN", "stable-x86_64-pc-windows-msvc"),
        (
            "PROCESSOR_IDENTIFIER",
            "Intel64 Family 6 Model 154 Stepping 3, GenuineIntel",
        ),
        ("NUMBER_OF_PROCESSORS", "16"),
        ("npm_config_registry", "https://registry.npmjs.org/"),
        ("GOPROXY", "https://proxy.golang.org,direct"),
        ("DBUS_SESSION_BUS_ADDRESS", "unix:path=/run/user/1000/bus"),
        ("GIT_AUTHOR_EMAIL", "dev@example.test"),
        ("NODE_OPTIONS", "--max-old-space-size=4096"),
        (
            "JAVA_HOME",
            r"C:\Program Files\Eclipse Adoptium\jdk-21.0.1.12-hotspot",
        ),
    ] {
        assert_shown(name, value);
    }
}

#[test]
fn an_empty_value_has_nothing_to_hide() {
    assert_shown("API_TOKEN", "");
}

#[test]
fn a_name_that_is_itself_a_credential_is_withheld() {
    let provider = fake_provider_token();

    let shown = variable(&provider, "1");

    assert_eq!(shown.name, MASK);
}

#[test]
fn a_path_holding_a_credential_is_withheld() {
    let provider = fake_provider_token();

    assert_eq!(text(&format!("/srv/{provider}/bin")), MASK);
    assert_eq!(text("/usr/local/bin"), "/usr/local/bin");
}
