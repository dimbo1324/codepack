//! What may be written where. Everything that goes into the report passes through
//! [`scrub`]; a secret reaches disk only through `Ctx::secret*`, into `SECRETS/`.

use homedeck_environment::MASK;
use homedeck_security::redact_secrets;

/// Report text with credentials removed: the userinfo of a URL (`https://user:token@host`)
/// and anything the exporter's own content redaction recognises.
pub(crate) fn scrub(text: &str) -> String {
    redact_secrets(&mask_url_credentials(text))
}

pub(crate) fn mask_url_credentials(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(position) = rest.find("://") {
        let (head, tail) = rest.split_at(position + 3);
        result.push_str(head);
        let authority_end = tail
            .find(|c: char| c == '/' || c == '?' || c == '#' || c.is_whitespace())
            .unwrap_or(tail.len());
        let (authority, remainder) = tail.split_at(authority_end);
        match authority.rfind('@') {
            Some(at) => {
                result.push_str(MASK);
                result.push_str(&authority[at..]);
            }
            None => result.push_str(authority),
        }
        rest = remainder;
    }
    result.push_str(rest);
    result
}

/// A file name derived from data (a network name, a task path, a profile): no separator,
/// no reserved character, no dots-only name, bounded length.
pub(crate) fn safe_name(raw: &str) -> String {
    let mut name: String = raw
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    name = name.trim().trim_end_matches('.').to_string();
    if name.is_empty() {
        name.push('_');
    }
    if name.chars().count() > 120 {
        name = name.chars().take(120).collect();
    }
    name
}

/// The machine's name as a folder-name part.
pub(crate) fn host_name() -> String {
    let raw = ["COMPUTERNAME", "HOSTNAME", "HOST"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|v| !v.trim().is_empty()))
        .or_else(|| {
            std::fs::read_to_string("/etc/hostname")
                .ok()
                .map(|text| text.trim().to_string())
                .filter(|v| !v.is_empty())
        })
        .unwrap_or_else(|| "host".to_string());
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches('.').to_string();
    if cleaned.is_empty() {
        "host".to_string()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_credentials_are_masked_and_the_host_survives() {
        let masked = scrub("proxy = http://alice:s3cr3t-token@proxy.example:8080/path");
        assert!(!masked.contains("s3cr3t-token"), "{masked}");
        assert!(!masked.contains("alice"), "{masked}");
        assert!(masked.contains("@proxy.example:8080/path"), "{masked}");
    }

    #[test]
    fn a_url_without_credentials_is_untouched() {
        let text = "url = https://example.com/a@b";
        assert_eq!(mask_url_credentials(text), text);
    }

    #[test]
    fn a_keyword_assignment_is_redacted() {
        let masked = scrub("API_KEY=totally-fake-value-0001\nNAME=plain");
        assert!(!masked.contains("totally-fake-value-0001"), "{masked}");
        assert!(masked.contains("NAME=plain"));
    }

    #[test]
    fn ordinary_text_is_left_alone() {
        let text = "Name   State   StartMode\nspooler Running Auto\n";
        assert_eq!(scrub(text), text);
    }

    #[test]
    fn data_derived_names_cannot_leave_their_folder() {
        assert_eq!(safe_name("..\\..\\evil"), ".._.._evil");
        assert_eq!(safe_name("a/b:c"), "a_b_c");
        assert_eq!(safe_name("..."), "_");
        assert_eq!(safe_name(""), "_");
        assert_eq!(safe_name(&"x".repeat(400)).chars().count(), 120);
    }

    #[test]
    fn the_host_name_is_a_safe_folder_part() {
        let name = host_name();
        assert!(!name.is_empty());
        assert!(!name.contains(['/', '\\', ':', ' ']));
    }
}
