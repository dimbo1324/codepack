//! Browser profiles, extensions and bookmarks, read from the profile folders in this
//! process. Bookmarks are copied; history, cookies and saved logins never are.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::ctx::Ctx;
use crate::error::SectionResult;
use crate::safety::safe_name;
use crate::sources::UserDirs;

const BOOKMARKS: &str = "bookmarks";

pub(crate) fn chromium(ctx: &mut Ctx<'_>) -> SectionResult {
    let Some(dirs) = UserDirs::current(ctx.os()) else {
        ctx.note("the user's home folder could not be found");
        return Ok(());
    };
    let browsers = dirs.chromium_browsers();
    if browsers.is_empty() {
        ctx.note("no Chromium-based browser profile found");
        return Ok(());
    }
    ctx.ok_step();
    for (name, root) in browsers {
        for profile in chromium_profiles(&root) {
            ctx.check()?;
            let profile_name = profile
                .file_name()
                .map_or_else(|| name.to_string(), |n| n.to_string_lossy().into_owned());
            ctx.heading(&format!("{name} / {profile_name}"));
            let bookmarks = profile.join("Bookmarks");
            if bookmarks.is_file() {
                let file = format!("{}_{}_Bookmarks.json", name, profile_name.replace(' ', ""));
                ctx.copy_file_to(BOOKMARKS, &bookmarks, Some(&file));
            }
            for extension in chromium_extensions(&profile.join("Extensions")) {
                ctx.line(&extension);
            }
        }
    }
    ctx.blank();
    ctx.note(
        "restore Chromium bookmarks by replacing the profile's Bookmarks file while the browser is closed, or through sync",
    );
    Ok(())
}

fn chromium_profiles(root: &Path) -> Vec<PathBuf> {
    let mut profiles: Vec<PathBuf> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name == "Default" || name.starts_with("Profile ")
        })
        .map(|entry| entry.path())
        .collect();
    profiles.sort();
    if profiles.is_empty() && root.join("Bookmarks").is_file() {
        profiles.push(root.to_path_buf());
    }
    profiles
}

fn chromium_extensions(root: &Path) -> Vec<String> {
    let mut lines = Vec::new();
    for entry in fs::read_dir(root).into_iter().flatten().flatten() {
        if !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let id = entry.file_name().to_string_lossy().into_owned();
        let mut versions: Vec<PathBuf> = fs::read_dir(entry.path())
            .into_iter()
            .flatten()
            .flatten()
            .filter(|v| v.file_type().is_ok_and(|t| t.is_dir()))
            .map(|v| v.path())
            .collect();
        versions.sort();
        let Some(latest) = versions.pop() else {
            continue;
        };
        let version = latest
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let name = extension_name(&latest).unwrap_or_else(|| id.clone());
        lines.push(format!("  {name}  [{id}]  {version}"));
    }
    lines.sort();
    lines
}

/// The manifest's name, resolving an `__MSG_key__` placeholder through `_locales`.
fn extension_name(directory: &Path) -> Option<String> {
    let manifest: Value =
        serde_json::from_slice(&fs::read(directory.join("manifest.json")).ok()?).ok()?;
    let name = manifest.get("name")?.as_str()?.to_string();
    let Some(key) = name
        .strip_prefix("__MSG_")
        .and_then(|rest| rest.strip_suffix("__"))
    else {
        return Some(name);
    };
    let default_locale = manifest
        .get("default_locale")
        .and_then(Value::as_str)
        .unwrap_or("");
    for locale in ["en", "en_US", "ru", default_locale] {
        if locale.is_empty() {
            continue;
        }
        let messages = directory
            .join("_locales")
            .join(locale)
            .join("messages.json");
        let Ok(bytes) = fs::read(messages) else {
            continue;
        };
        let Ok(Value::Object(map)) = serde_json::from_slice::<Value>(&bytes) else {
            continue;
        };
        let hit = map
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .and_then(|(_, v)| v.get("message"))
            .and_then(Value::as_str);
        if let Some(found) = hit {
            return Some(found.to_string());
        }
    }
    Some(name)
}

pub(crate) fn firefox(ctx: &mut Ctx<'_>) -> SectionResult {
    let Some(dirs) = UserDirs::current(ctx.os()) else {
        ctx.note("the user's home folder could not be found");
        return Ok(());
    };
    let root = dirs.firefox_root();
    let ini = root.join("profiles.ini");
    let Ok(ini_text) = fs::read_to_string(&ini) else {
        ctx.note("Firefox was not found");
        return Ok(());
    };
    ctx.ok_step();
    ctx.heading("profiles.ini");
    ctx.line(ini_text.trim_end());
    let mut profiles: Vec<PathBuf> = fs::read_dir(root.join("Profiles"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .map(|entry| entry.path())
        .collect();
    profiles.sort();
    for profile in profiles {
        ctx.check()?;
        let name = profile
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        ctx.heading(&format!("Firefox / {name}"));
        let backups = profile.join("bookmarkbackups");
        if backups.is_dir() {
            ctx.copy_tree_to(
                BOOKMARKS,
                &backups,
                &format!("Firefox_{}_bookmarkbackups", safe_name(&name)),
            );
        }
        for line in firefox_extensions(&profile.join("extensions.json")) {
            ctx.line(&line);
        }
    }
    ctx.blank();
    ctx.note("bookmark backups are restored from Firefox's Bookmarks > Manage Bookmarks > Import and Backup > Restore");
    ctx.note("places.sqlite is not copied: it also holds the browsing history");
    Ok(())
}

fn firefox_extensions(file: &Path) -> Vec<String> {
    let Ok(bytes) = fs::read(file) else {
        return Vec::new();
    };
    let Ok(json) = serde_json::from_slice::<Value>(&bytes) else {
        return Vec::new();
    };
    let mut lines: Vec<String> = json
        .get("addons")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|addon| {
            addon.get("type").and_then(Value::as_str) == Some("extension")
                && addon.get("location").and_then(Value::as_str) == Some("app-profile")
        })
        .map(|addon| {
            let text = |key: &str| {
                addon
                    .get(key)
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string()
            };
            let name = addon
                .pointer("/defaultLocale/name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let active = addon
                .get("active")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            format!(
                "  {name}  [{}]  {}  active: {active}",
                text("id"),
                text("version")
            )
        })
        .collect();
    lines.sort();
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_localised_extension_name_is_resolved_through_its_locale_file() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("manifest.json"),
            r#"{"name":"__MSG_appName__","default_locale":"en"}"#,
        )
        .unwrap();
        let locale = dir.path().join("_locales").join("en");
        fs::create_dir_all(&locale).unwrap();
        fs::write(
            locale.join("messages.json"),
            r#"{"appname":{"message":"Ad Shield"}}"#,
        )
        .unwrap();

        assert_eq!(extension_name(dir.path()).as_deref(), Some("Ad Shield"));
    }

    #[test]
    fn a_plain_extension_name_is_used_as_is() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("manifest.json"), r#"{"name":"Plain"}"#).unwrap();
        assert_eq!(extension_name(dir.path()).as_deref(), Some("Plain"));
    }

    #[test]
    fn only_user_installed_firefox_extensions_are_listed() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("extensions.json");
        fs::write(
            &file,
            r#"{"addons":[
              {"type":"extension","location":"app-profile","id":"a@x","version":"1","active":true,"defaultLocale":{"name":"Alpha"}},
              {"type":"extension","location":"app-builtin","id":"b@x","version":"2","active":true,"defaultLocale":{"name":"Builtin"}}
            ]}"#,
        )
        .unwrap();
        let lines = firefox_extensions(&file);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("Alpha"));
    }

    #[test]
    fn profiles_are_default_and_numbered_ones() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["Default", "Profile 1", "Crashpad", "System Profile"] {
            fs::create_dir_all(dir.path().join(name)).unwrap();
        }
        let names: Vec<String> = chromium_profiles(dir.path())
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["Default", "Profile 1"]);
    }
}
