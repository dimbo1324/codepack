use std::fmt;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::safety::scrub;

/// A value that may only be written into `SECRETS/`. It cannot be printed: `Debug` shows
/// nothing of it, and the only way out is `Ctx::secret_file`.
pub(crate) struct Secret(Vec<u8>);

impl Secret {
    pub(crate) fn new(text: impl Into<String>) -> Self {
        Self(text.into().into_bytes())
    }

    pub(crate) fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret(<withheld>)")
    }
}

/// Appends, so one file can collect several values (every volume's recovery key).
pub(super) fn write_new_or_append(path: &Path, secret: &Secret) -> std::io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    make_private(path);
    file.write_all(&secret.0)?;
    if !secret.0.ends_with(b"\n") {
        file.write_all(b"\n")?;
    }
    Ok(())
}

/// Only the owner may read it, where the OS has such a thing; on Windows the folder keeps
/// the access list it inherits from where it was written, and nothing is changed here (the
/// result README says so).
#[cfg(unix)]
pub(super) fn make_private(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let mode = if path.is_dir() { 0o700 } else { 0o600 };
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
}

#[cfg(not(unix))]
pub(super) fn make_private(_path: &Path) {}

/// Whether a configuration file carries credentials and so belongs in `SECRETS/`.
pub(super) fn holds_credentials(path: &Path, text: &str) -> bool {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if matches!(
        name.as_str(),
        ".git-credentials" | ".netrc" | "_netrc" | "credentials" | "credentials.toml"
    ) {
        return true;
    }
    let lower = text.to_lowercase();
    lower.contains("_authtoken")
        || lower.contains("_password")
        || lower.contains("password 51:b:")
        || has_credential_key(&lower)
        || scrub(text) != text
}

const CREDENTIAL_WORDS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "apikey",
    "api_key",
    "presharedkey",
    "privatekey",
];

/// Structured formats keep a key and its value apart (JSON, XML, plists, INI), which the
/// text redactor's `key=value` patterns do not see. A name is enough: over-matching only
/// moves a file into `SECRETS/`.
fn has_credential_key(lower: &str) -> bool {
    if lower.contains("_auth=") || lower.contains("_auth =") || lower.contains("\"auth\"") {
        return true;
    }
    CREDENTIAL_WORDS.iter().any(|word| {
        lower.contains(&format!("\"{word}\""))
            || lower.contains(&format!("<{word}"))
            || lower.contains(&format!("{word}="))
    }) || lower.split("<key>").skip(1).any(|rest| {
        let name = rest.split("</key>").next().unwrap_or("");
        CREDENTIAL_WORDS.iter().any(|word| name.contains(word))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_prints_nothing_of_itself() {
        let secret = Secret::new("hunter2-hunter2");
        assert!(!format!("{secret:?}").contains("hunter2"));
    }

    #[test]
    fn credential_files_and_credential_content_are_recognised() {
        assert!(holds_credentials(Path::new("/home/a/.git-credentials"), ""));
        assert!(holds_credentials(
            Path::new("/home/a/.npmrc"),
            "//registry.npmjs.org/:_authToken=abc"
        ));
        assert!(!holds_credentials(
            Path::new("/home/a/.gitconfig"),
            "[user]\n\tname = A\n"
        ));
    }

    #[test]
    fn appending_collects_several_values() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.txt");
        write_new_or_append(&path, &Secret::new("one")).unwrap();
        write_new_or_append(&path, &Secret::new("two\n")).unwrap();
        assert_eq!(std::fs::read_to_string(path).unwrap(), "one\ntwo\n");
    }

    #[test]
    fn structured_credential_formats_are_recognised() {
        let cases: &[(&str, &str)] = &[
            (
                ".npmrc",
                "_auth=dXNlcjpwYXNzd29yZA==
",
            ),
            (
                "config.json",
                "{\"auths\":{\"ghcr.io\":{\"auth\":\"dXNlcjpwYXNz\"}}}",
            ),
            ("x.json", "{\"password\": \"hunter2hunter2\"}"),
            ("s.json", "{\"env\": {\"TOKEN\": \"abcdef1234567890\"}}"),
            (
                "a.plist",
                "<key>API_TOKEN</key>
<string>s3cr3tvalue12345</string>",
            ),
            ("a.xml", "<Task><Password>hunter2hunter2</Password></Task>"),
            (
                "a.pbk",
                "[VPN]
PreSharedKey=hunter2hunter2
",
            ),
        ];
        for (name, text) in cases {
            assert!(holds_credentials(Path::new(name), text), "{name}: {text}");
        }
        assert!(!holds_credentials(
            Path::new("a.plist"),
            "<key>Label</key><string>com.example.job</string>"
        ));
    }
}
