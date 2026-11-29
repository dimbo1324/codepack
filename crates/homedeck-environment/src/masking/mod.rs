//! Deciding what may be shown. Everything here errs towards masking: a hidden harmless
//! value costs a click, a shown credential cannot be taken back (invariant I3).
//!
//! The whole value is replaced, never a part of it, so no prefix, length or neighbouring
//! text of a secret survives.

mod name;
#[cfg(test)]
mod tests;
mod value;

use std::path::Path;

use homedeck_security::patterns::provider::{find_provider_matches, find_telegram_matches};
use homedeck_security::redact_secrets;

use crate::report::EnvVar;

/// What stands in for anything withheld.
pub const MASK: &str = "<REDACTED>";

pub(crate) fn variable(name: &str, value: &str) -> EnvVar {
    let masked = !value.is_empty()
        && (name::is_secret(name)
            || value::is_secret(value)
            || redaction_changes(&format!("{name}={value}")));
    EnvVar {
        name: shown_name(name),
        value: if masked { MASK } else { value }.to_string(),
        masked,
    }
}

/// A path as it may be reported.
pub(crate) fn path(path: &Path) -> String {
    text(&path.to_string_lossy())
}

/// Free text with no name to judge it by.
pub(crate) fn text(text: &str) -> String {
    if value::is_secret(text) {
        MASK.to_string()
    } else {
        text.to_string()
    }
}

/// Whether the exporter's own content redaction would rewrite this text.
fn redaction_changes(text: &str) -> bool {
    redact_secrets(text) != text
}

/// A name is only withheld when it contains a credential of a known shape; judging names
/// by randomness would hide ordinary long ones.
fn shown_name(name: &str) -> String {
    if find_provider_matches(name).is_empty() && find_telegram_matches(name).is_empty() {
        name.to_string()
    } else {
        MASK.to_string()
    }
}
