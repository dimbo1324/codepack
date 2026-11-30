use std::fs;
use std::path::Path;

use crate::ctx::{Ctx, Secret};
use crate::error::SectionResult;
use crate::exec::CommandSpec;

/// The text of the first `<tag>…</tag>`, or nothing. A Wi-Fi profile is small, regular XML
/// written by Windows, so this is enough and reads no more than it needs.
pub(super) fn tag(xml: &str, name: &str) -> Option<String> {
    let open = format!("<{name}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&format!("</{name}>"))? + start;
    Some(xml[start..end].trim().to_string())
}

/// The profile without its `<keyMaterial>` elements. Without `key=clear` Windows still
/// writes the key as a DPAPI blob, which opens on this account; a run that withholds secrets
/// keeps none of it.
pub(super) fn strip_key_material(xml: &str) -> String {
    const OPEN: &str = "<keyMaterial>";
    const CLOSE: &str = "</keyMaterial>";
    let mut text = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(start) = rest.find(OPEN) {
        text.push_str(&rest[..start]);
        match rest[start..].find(CLOSE) {
            Some(end) => rest = &rest[start + end + CLOSE.len()..],
            None => return text,
        }
    }
    text.push_str(rest);
    text
}

/// `(network, authentication)` of one exported profile: no key.
pub(super) fn describe(xml: &str) -> (String, String) {
    (
        tag(xml, "name").unwrap_or_else(|| "?".to_string()),
        tag(xml, "authentication").unwrap_or_default(),
    )
}

fn xml_files(directory: &Path) -> Vec<std::path::PathBuf> {
    let mut files: Vec<_> = fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("xml"))
        })
        .collect();
    files.sort();
    files
}

pub(super) fn wifi(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show(
        "Saved networks",
        &CommandSpec::new("netsh", &["wlan", "show", "profiles"]),
    );
    ctx.check()?;
    let restore =
        "restore one network with: netsh wlan add profile filename=\"<file>.xml\" user=all";

    if ctx.wants_secrets() {
        // Keys in clear text: the folder is below SECRETS/ and nowhere else.
        let Some(marker) = ctx.secret_path("wifi/profiles.txt") else {
            return Ok(());
        };
        let Some(directory) = marker.parent().map(Path::to_path_buf) else {
            return Ok(());
        };
        let folder_arg = format!("folder={}", directory.display());
        ctx.run(&CommandSpec::new(
            "netsh",
            &["wlan", "export", "profile", "key=clear", &folder_arg],
        ));
        let mut table = String::from("Wi-Fi networks and their passwords\n\n");
        let mut networks = Vec::new();
        for file in xml_files(&directory) {
            let Ok(xml) = fs::read_to_string(&file) else {
                continue;
            };
            ctx.adopt_secret(&file);
            let (name, authentication) = describe(&xml);
            let password = tag(&xml, "keyMaterial").unwrap_or_else(|| "(none)".to_string());
            table.push_str(&format!("{name}\t{authentication}\t{password}\n"));
            networks.push((name, authentication));
        }
        ctx.heading("Exported profiles (passwords are in SECRETS/wifi/ only)");
        if networks.is_empty() {
            ctx.note(
                "no profiles were exported (no Wi-Fi adapter, or administrator rights are needed)",
            );
        } else {
            for (name, authentication) in &networks {
                ctx.line(&format!("{name}   [{authentication}]"));
            }
            ctx.secret_file(
                "wifi/passwords.txt",
                "the Wi-Fi passwords",
                &Secret::new(table),
            );
        }
    } else if let Some(directory) = ctx.backup_dir("wifi") {
        let folder_arg = format!("folder={}", directory.display());
        ctx.run(&CommandSpec::new(
            "netsh",
            &["wlan", "export", "profile", &folder_arg],
        ));
        ctx.heading("Exported profiles (without passwords)");
        let files = xml_files(&directory);
        for file in &files {
            let Ok(xml) = fs::read_to_string(file) else {
                ctx.fail_step("a Wi-Fi profile could not be read to remove its stored key");
                let _ = fs::remove_file(file);
                continue;
            };
            let (name, authentication) = describe(&xml);
            ctx.line(&format!("{name}   [{authentication}]"));
            if fs::write(file, strip_key_material(&xml)).is_err() {
                ctx.fail_step("a Wi-Fi profile could not be rewritten without its stored key");
                let _ = fs::remove_file(file);
            }
        }
        ctx.adopt(&directory);
        if files.is_empty() {
            ctx.note("no profiles were exported (no Wi-Fi adapter)");
        }
        ctx.note("passwords were not read: secrets are not included in this run");
    }
    ctx.note(restore);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROFILE: &str = "<WLANProfile><name>Home</name><MSM><security><authEncryption><authentication>WPA2PSK</authentication></authEncryption><sharedKey><keyMaterial>pa55</keyMaterial></sharedKey></security></MSM></WLANProfile>";

    #[test]
    fn a_profile_is_described_without_its_key() {
        assert_eq!(
            describe(PROFILE),
            ("Home".to_string(), "WPA2PSK".to_string())
        );
    }

    #[test]
    fn the_stored_key_is_removed_and_the_rest_kept() {
        let stripped = strip_key_material(PROFILE);
        assert!(!stripped.contains("pa55") && !stripped.contains("keyMaterial"));
        assert!(stripped.contains("<name>Home</name>") && stripped.contains("WPA2PSK"));
        assert_eq!(strip_key_material("<a>x</a>"), "<a>x</a>");
        assert_eq!(strip_key_material("<a><keyMaterial>cut"), "<a>");
    }

    #[test]
    fn the_key_is_found_by_its_tag() {
        assert_eq!(tag(PROFILE, "keyMaterial").as_deref(), Some("pa55"));
        assert_eq!(tag(PROFILE, "absent"), None);
    }
}
