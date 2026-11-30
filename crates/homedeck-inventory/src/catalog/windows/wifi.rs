use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::ctx::{Ctx, Secret};
use crate::error::SectionResult;
use crate::exec::CommandSpec;
use crate::safety::safe_name;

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

fn xml_files(directory: &Path) -> Vec<PathBuf> {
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

const SHORT_SCRATCH_CHARS: usize = 100;

/// Where the profiles are exported first. `netsh wlan export` builds each file name from the
/// profile name and cuts it to fit Windows' path limit, so a long result folder makes two
/// profiles collide and one overwrite the other without any message. The user's temp folder
/// is private to the account and normally short; when it is not, the root of the result
/// volume is the next shortest place that needs no new rights.
fn scratch_parents(temp: &Path, result_root: &Path) -> Vec<PathBuf> {
    let mut parents = Vec::new();
    if temp.as_os_str().len() <= SHORT_SCRATCH_CHARS {
        parents.push(temp.to_path_buf());
    }
    let mut volume = PathBuf::new();
    for part in result_root.components().take(2) {
        if matches!(part, Component::Prefix(_) | Component::RootDir) {
            volume.push(part.as_os_str());
        }
    }
    if volume.has_root() {
        parents.push(volume);
    }
    if parents.is_empty() {
        parents.push(temp.to_path_buf());
    }
    parents
}

/// A fresh, empty, exclusively created folder that is removed when it goes out of scope,
/// whatever ended the section: success, failure, cancellation or a panic.
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn create(result_root: &Path) -> Option<Self> {
        let pid = std::process::id();
        for parent in scratch_parents(&std::env::temp_dir(), result_root) {
            for attempt in 0..100u32 {
                let name = if attempt == 0 {
                    format!("hdw{pid}")
                } else {
                    format!("hdw{pid}_{attempt}")
                };
                let path = parent.join(name);
                match fs::create_dir(&path) {
                    Ok(()) => return Some(Self { path }),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(_) => break,
                }
            }
        }
        None
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// The five predefined XML entities back to characters, so a name such as `A &amp; B`
/// becomes the file name `A & B`.
fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// `<name>.xml`, or `<name>_2.xml`, `_3`, … when the name is taken. Names compare without
/// regard to case, as the file system does, and the chosen one is recorded in `taken`.
fn unique_file_name(profile_name: &str, taken: &mut HashSet<String>) -> String {
    let stem = safe_name(&unescape(profile_name));
    let mut candidate = format!("{stem}.xml");
    let mut number = 2;
    while !taken.insert(candidate.to_lowercase()) {
        candidate = format!("{stem}_{number}.xml");
        number += 1;
    }
    candidate
}

/// How many distinct saved networks `netsh wlan show profiles` lists. The labels are
/// translated by Windows, so a profile is any indented `label : value` line with a value
/// that is not `<None>`; the per-interface headings have no value and the same network
/// listed under two interfaces counts once.
fn count_profiles(listing: &str) -> usize {
    let mut names = HashSet::new();
    for line in listing.lines() {
        if !line.starts_with([' ', '\t']) {
            continue;
        }
        let Some((label, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        if label.trim().is_empty() || value.is_empty() || value == "<None>" {
            continue;
        }
        names.insert(value.to_string());
    }
    names.len()
}

struct Exported {
    name: String,
    authentication: String,
    xml: String,
}

fn read_exported(scratch: &Scratch) -> Vec<Exported> {
    xml_files(&scratch.path)
        .iter()
        .filter_map(|file| fs::read_to_string(file).ok())
        .map(|xml| {
            let (name, authentication) = describe(&xml);
            Exported {
                name,
                authentication,
                xml,
            }
        })
        .collect()
}

pub(super) fn wifi(ctx: &mut Ctx<'_>) -> SectionResult {
    let listing = ctx.run(&CommandSpec::new("netsh", &["wlan", "show", "profiles"]));
    ctx.heading("Saved networks");
    let listed = if listing.usable() {
        ctx.line(listing.stdout.trim_end());
        Some(count_profiles(&listing.stdout))
    } else {
        ctx.note("the list of saved networks could not be read");
        None
    };
    ctx.check()?;
    let restore =
        "restore one network with: netsh wlan add profile filename=\"<file>.xml\" user=all";

    let secrets = ctx.wants_secrets();
    let target = if secrets {
        ctx.secret_path("wifi/profiles.txt")
            .and_then(|marker| marker.parent().map(Path::to_path_buf))
    } else {
        ctx.backup_dir("wifi")
    };
    let Some(target) = target else {
        ctx.note(restore);
        return Ok(());
    };
    let Some(scratch) = Scratch::create(ctx.result_root()) else {
        ctx.fail_step("no short private folder could be created to export the Wi-Fi profiles");
        ctx.note(restore);
        return Ok(());
    };
    let folder_arg = format!("folder={}", scratch.path.display());
    let mut args = vec!["wlan", "export", "profile", folder_arg.as_str()];
    if secrets {
        args.push("key=clear");
    }
    ctx.run(&CommandSpec::new("netsh", &args));
    ctx.check()?;

    let profiles = read_exported(&scratch);
    drop(scratch);
    let mut taken = HashSet::new();
    let mut table = String::from("Wi-Fi networks and their passwords\n\n");
    let mut networks = Vec::new();
    for profile in &profiles {
        let file = target.join(unique_file_name(&profile.name, &mut taken));
        let body = if secrets {
            profile.xml.clone()
        } else {
            strip_key_material(&profile.xml)
        };
        if fs::write(&file, body).is_err() {
            let _ = fs::remove_file(&file);
            ctx.fail_step("a Wi-Fi profile could not be written to the result folder");
            continue;
        }
        if secrets {
            ctx.adopt_secret(&file);
            let password = tag(&profile.xml, "keyMaterial").unwrap_or_else(|| "(none)".to_string());
            table.push_str(&format!(
                "{}\t{}\t{password}\n",
                profile.name, profile.authentication
            ));
        } else {
            ctx.adopt(&file);
        }
        networks.push((profile.name.clone(), profile.authentication.clone()));
    }

    if secrets {
        ctx.heading("Exported profiles (passwords are in SECRETS/wifi/ only)");
    } else {
        ctx.heading("Exported profiles (without passwords)");
    }
    if networks.is_empty() {
        ctx.note(if secrets {
            "no profiles were exported (no Wi-Fi adapter, or administrator rights are needed)"
        } else {
            "no profiles were exported (no Wi-Fi adapter)"
        });
    }
    for (name, authentication) in &networks {
        ctx.line(&format!("{name}   [{authentication}]"));
    }
    if secrets && !networks.is_empty() {
        ctx.secret_file(
            "wifi/passwords.txt",
            "the Wi-Fi passwords",
            &Secret::new(table),
        );
    }
    if !secrets {
        ctx.note("passwords were not read: secrets are not included in this run");
    }
    if let Some(listed) = listed
        && networks.len() < listed
    {
        ctx.fail_step(&format!(
            "{} of {listed} saved Wi-Fi networks were exported",
            networks.len()
        ));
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

    #[test]
    fn colliding_names_get_a_number() {
        let mut taken = HashSet::new();
        assert_eq!(unique_file_name("Home", &mut taken), "Home.xml");
        assert_eq!(unique_file_name("home", &mut taken), "home_2.xml");
        assert_eq!(unique_file_name("HOME", &mut taken), "HOME_3.xml");
        assert_eq!(unique_file_name("A &amp; B/c", &mut taken), "A & B_c.xml");
        assert_eq!(unique_file_name("", &mut taken), "_.xml");
    }

    #[test]
    fn saved_networks_are_counted_in_any_language() {
        let listing = "\nProfiles on interface Wi-Fi:\n\nGroup policy profiles (read only)\n---------------------------------\n    <None>\n\nUser profiles\n-------------\n    All User Profile     : Home\n    All User Profile     : Cafe\n\nProfiles on interface Wi-Fi 2:\n\n    Profil pour tous les utilisateurs : Home\n    Profil utilisateur : Office\n";
        assert_eq!(count_profiles(listing), 3);
        assert_eq!(count_profiles(""), 0);
        assert_eq!(count_profiles("    <None>\n"), 0);
    }

    #[cfg(windows)]
    #[test]
    fn a_long_temp_folder_falls_back_to_the_volume_root() {
        let long = PathBuf::from(format!("C:\\{}", "x".repeat(150)));
        let result = PathBuf::from("D:\\Users\\me\\out");
        let parents = scratch_parents(&long, &result);
        assert!(!parents.contains(&long));
        assert_eq!(parents, vec![PathBuf::from("D:\\")]);
        let short = PathBuf::from("C:\\T");
        assert_eq!(scratch_parents(&short, &result)[0], short);
    }

    #[cfg(windows)]
    #[test]
    fn the_scratch_folder_is_removed_when_dropped() {
        let result = tempfile::tempdir().unwrap();
        let scratch = Scratch::create(result.path()).unwrap();
        let path = scratch.path.clone();
        fs::write(path.join("a.xml"), "x").unwrap();
        let second = Scratch::create(result.path()).unwrap();
        assert_ne!(second.path, path);
        drop(scratch);
        assert!(!path.exists());
        let other = second.path.clone();
        drop(second);
        assert!(!other.exists());
    }
}
