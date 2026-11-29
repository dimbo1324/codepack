//! Whether a value gives itself away, whatever it is called.

use homedeck_security::patterns::entropy::entropy_findings;

use super::{name, redaction_changes};

/// A run this long with no separator in it is not a word somebody typed.
const OPAQUE_RUN_MIN_LEN: usize = 20;
/// Inside a file system path only a much longer, mixed-case run counts: directory names
/// that merely look random are common there.
const OPAQUE_PATH_RUN_MIN_LEN: usize = 32;
/// The shortest hex string treated as key material once its dashes are removed.
const HEX_MIN_LEN: usize = 32;

pub(super) fn is_secret(value: &str) -> bool {
    // The exporter's redaction covers provider signatures, PEM headers, keyword
    // assignments, HTTP auth headers and passwords inside URLs.
    redaction_changes(value)
        || has_url_userinfo(value)
        || has_secret_assignment(value)
        || has_opaque_token(value)
}

/// `scheme://anything@host`, and the scheme-less `user:password@host` that proxy
/// variables accept. A lone user name counts: access tokens are passed that way.
fn has_url_userinfo(value: &str) -> bool {
    value
        .split(|c: char| c.is_whitespace() || matches!(c, ';' | ',' | '"' | '\''))
        .any(|item| {
            if item.contains("://") {
                item.split("://").skip(1).any(authority_has_userinfo)
            } else {
                !is_file_system_path(item)
                    && item
                        .rsplit_once('@')
                        .is_some_and(|(userinfo, _)| userinfo.contains(':'))
            }
        })
}

/// `rest` is everything after `://`. A password holding an unencoded `/`, `?` or `#`
/// cuts the authority short; what is left then reads as `host:port` with a port that is
/// not a number, while the `@` turns up further along.
fn authority_has_userinfo(rest: &str) -> bool {
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    authority.contains('@')
        || (rest.contains('@')
            && authority
                .rsplit_once(':')
                .is_some_and(|(_, port)| !port.bytes().all(|byte| byte.is_ascii_digit())))
}

/// `…;Pwd=x`, `?access_token=x`, `-Dtrust.password=x`, `{"auth":"x"}`, `--password x`.
fn has_secret_assignment(value: &str) -> bool {
    let mut items = value
        .split(|c: char| {
            c.is_whitespace() || matches!(c, ';' | '&' | '?' | ',' | '|' | '{' | '}' | '[' | ']')
        })
        .filter(|item| !item.is_empty())
        .peekable();

    while let Some(item) = items.next() {
        let item = item.replace(['"', '\''], "");
        match item.split_once(['=', ':']) {
            Some((key, assigned)) => {
                // What follows may be the next item, as in `{"password": "x"}`. A key
                // containing a slash is a path in a list, not a key.
                let has_value = !assigned.is_empty() || items.peek().is_some();
                if has_value && !key.contains(['/', '\\']) && name::is_secret_key(key) {
                    return true;
                }
            }
            None => {
                let takes_next = item.starts_with('-') && name::is_secret_key(&item);
                if takes_next && items.peek().is_some_and(|next| !next.starts_with('-')) {
                    return true;
                }
            }
        }
    }
    false
}

/// A random-looking token, judged by the exporter's entropy detector and then by shape,
/// because entropy alone also flags names such as `stable-x86_64-pc-windows-msvc`.
fn has_opaque_token(value: &str) -> bool {
    value
        .split(|c: char| c.is_whitespace() || matches!(c, ';' | ',' | '"' | '\''))
        .any(|item| {
            if item.contains("://") {
                item.split(['/', '?', '&', '=', '#', ':'])
                    .any(has_random_run)
            } else {
                item.split([':', '=']).any(|piece| {
                    if is_file_system_path(piece) {
                        piece.split(['/', '\\', '-', '_', '.']).any(is_key_in_path)
                    } else {
                        has_random_run(piece)
                    }
                })
            }
        })
}

fn is_file_system_path(piece: &str) -> bool {
    // A `+` or a single leading slash is how a base64 key can imitate a Unix path.
    piece.contains('\\')
        || piece.starts_with("~/")
        || piece.starts_with("./")
        || piece.starts_with("../")
        || (piece.starts_with('/') && piece.matches('/').count() > 1 && !piece.contains("+/"))
}

fn has_random_run(piece: &str) -> bool {
    entropy_findings(piece).iter().any(|found| {
        let token = &piece[found.start..found.end];
        is_mixed(token) || is_hex_key(token) || longest_run(token) >= OPAQUE_RUN_MIN_LEN
    })
}

fn is_key_in_path(segment: &str) -> bool {
    segment.len() >= OPAQUE_PATH_RUN_MIN_LEN
        && is_mixed(segment)
        && !entropy_findings(segment).is_empty()
}

fn is_mixed(token: &str) -> bool {
    token.contains(|c: char| c.is_ascii_uppercase())
        && token.contains(|c: char| c.is_ascii_lowercase())
        && token.contains(|c: char| c.is_ascii_digit())
}

fn is_hex_key(token: &str) -> bool {
    let digits = token.chars().filter(|c| *c != '-');
    digits.clone().count() >= HEX_MIN_LEN && digits.into_iter().all(|c| c.is_ascii_hexdigit())
}

fn longest_run(token: &str) -> usize {
    token
        .split(|c: char| !c.is_ascii_alphanumeric())
        .map(str::len)
        .max()
        .unwrap_or(0)
}
