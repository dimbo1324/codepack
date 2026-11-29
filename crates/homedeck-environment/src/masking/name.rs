//! Whether a name announces that what it holds is secret. Wider than the exporter's
//! keyword list on purpose: that one rewrites source files and must not over-reach,
//! while here the cost of over-reaching is one hidden value.

/// Matched anywhere in the name.
const SECRET_FRAGMENTS: &[&str] = &[
    "SECRET",
    "TOKEN",
    "PASSWORD",
    "PASSWD",
    "PASSPHRASE",
    "CREDENTIAL",
    "APIKEY",
    "PRIVATE",
    "COOKIE",
    "WEBHOOK",
    "CONNECTIONSTRING",
    "CONNECTION_STRING",
    "CONNSTR",
    "DATABASE_URL",
];

/// Matched against a whole `_`, `-` or `.` separated part, where a fragment match would
/// catch `PATH` or `AUTHOR`.
const SECRET_PARTS: &[&str] = &[
    "AUTH",
    "AUTHORIZATION",
    "CREDS",
    "DSN",
    "KEYS",
    "PAT",
    "SALT",
    "SIG",
    "SIGNATURE",
];

/// Matched at the end of a part: `SSHPASS`, `APPKEY`, `MYSQL_PWD`.
const SECRET_PART_ENDINGS: &[&str] = &["KEY", "PASS", "PWD"];

/// The shell's working directory variables, which only look like passwords.
const WORKING_DIRECTORY_NAMES: &[&str] = &["PWD", "OLDPWD"];

/// For the name of an environment variable.
pub(super) fn is_secret(name: &str) -> bool {
    !WORKING_DIRECTORY_NAMES
        .iter()
        .any(|exempt| name.eq_ignore_ascii_case(exempt))
        && is_secret_key(name)
}

/// For a key found inside a value, such as `Pwd=` in a connection string.
pub(super) fn is_secret_key(key: &str) -> bool {
    let key = key.to_ascii_uppercase();
    SECRET_FRAGMENTS
        .iter()
        .any(|fragment| key.contains(fragment))
        || key.split(|c: char| !c.is_ascii_alphanumeric()).any(|part| {
            SECRET_PARTS.contains(&part)
                || SECRET_PART_ENDINGS
                    .iter()
                    .any(|ending| part.ends_with(ending))
        })
}
