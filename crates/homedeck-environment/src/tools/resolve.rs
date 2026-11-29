//! Executable lookup over the local absolute entries of `PATH` and nothing else: never
//! the current directory, never a relative entry, never a network share.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::host::{Host, is_local_absolute};

/// The Windows extensions that can be started directly. `PATHEXT` also lists script
/// types that need an interpreter, which are not followed.
const RUNNABLE_EXTENSIONS: &[&str] = &[".com", ".exe", ".bat", ".cmd"];
const PATHEXT_VARIABLE: &str = "PATHEXT";

pub(super) struct Resolver {
    directories: Vec<PathBuf>,
    suffixes: Vec<String>,
    search_path: OsString,
}

impl Resolver {
    pub(super) fn new(host: &Host) -> Self {
        let directories: Vec<PathBuf> = host
            .path_entries()
            .into_iter()
            .filter(|entry| is_local_absolute(entry))
            .collect();
        let suffixes = if cfg!(windows) {
            windows_suffixes(host.variable(PATHEXT_VARIABLE))
        } else {
            vec![String::new()]
        };
        // Joining fails only for an entry holding the separator; a child then gets no
        // search path rather than an unfiltered one.
        let search_path = std::env::join_paths(&directories).unwrap_or_default();
        Self {
            directories,
            suffixes,
            search_path,
        }
    }

    /// The `PATH` handed to probed tools, so what they start in turn is held to the same
    /// rule.
    pub(super) fn search_path(&self) -> &OsStr {
        &self.search_path
    }

    pub(super) fn resolve(&self, names: &[&str]) -> Option<PathBuf> {
        names.iter().find_map(|name| {
            self.directories.iter().find_map(|directory| {
                self.suffixes
                    .iter()
                    .map(|suffix| directory.join(format!("{name}{suffix}")))
                    .find(|candidate| is_executable(candidate) && !needs_installer(candidate))
            })
        })
    }
}

/// `PATHEXT`'s order, restricted to what can be started.
fn windows_suffixes(pathext: Option<&OsStr>) -> Vec<String> {
    let listed: Vec<String> = pathext
        .map(|value| {
            value
                .to_string_lossy()
                .split(';')
                .map(str::to_ascii_lowercase)
                .filter(|suffix| RUNNABLE_EXTENSIONS.contains(&suffix.as_str()))
                .collect()
        })
        .unwrap_or_default();
    if listed.is_empty() {
        RUNNABLE_EXTENSIONS
            .iter()
            .map(ToString::to_string)
            .collect()
    } else {
        listed
    }
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    const ANY_EXECUTE_BIT: u32 = 0o111;
    std::fs::metadata(path).is_ok_and(|metadata| {
        metadata.is_file() && metadata.permissions().mode() & ANY_EXECUTE_BIT != 0
    })
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
}

/// macOS ships stand-ins in `/usr/bin` that open an "install developer tools" window
/// when run on a machine without them. Looking at a report must not do that.
#[cfg(target_os = "macos")]
fn needs_installer(path: &Path) -> bool {
    const DEVELOPER_TOOL_MARKERS: &[&str] = &[
        "/Library/Developer/CommandLineTools",
        "/Applications/Xcode.app",
        "/var/db/xcode_select_link",
    ];
    let installed = DEVELOPER_TOOL_MARKERS
        .iter()
        .any(|marker| Path::new(marker).exists());
    !installed && is_apple_stand_in(path)
}

#[cfg(not(target_os = "macos"))]
fn needs_installer(_path: &Path) -> bool {
    false
}

#[cfg(any(target_os = "macos", test))]
fn is_apple_stand_in(path: &Path) -> bool {
    const STAND_INS: &[&str] = &["git", "python3", "pip3", "gcc", "clang", "make", "swift"];
    path.parent() == Some(Path::new("/usr/bin"))
        && path
            .file_name()
            .and_then(OsStr::to_str)
            .is_some_and(|name| STAND_INS.contains(&name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pathext_order_is_kept_and_script_types_are_dropped() {
        let suffixes = windows_suffixes(Some(OsStr::new(".VBS;.CMD;.JS;.EXE;.PS1")));

        assert_eq!(suffixes, [".cmd", ".exe"]);
    }

    #[test]
    fn a_missing_or_useless_pathext_falls_back_to_the_runnable_set() {
        for pathext in [None, Some(OsStr::new("")), Some(OsStr::new(".VBS"))] {
            assert_eq!(
                windows_suffixes(pathext),
                RUNNABLE_EXTENSIONS,
                "{pathext:?}"
            );
        }
    }

    #[test]
    fn only_the_stand_ins_in_usr_bin_are_recognised() {
        assert!(is_apple_stand_in(Path::new("/usr/bin/git")));
        assert!(!is_apple_stand_in(Path::new("/opt/homebrew/bin/git")));
        assert!(!is_apple_stand_in(Path::new("/usr/bin/ruby")));
    }

    /// The fixture lives under the current directory, which is exactly what a relative
    /// entry would reach.
    #[test]
    fn a_relative_entry_finds_nothing_even_when_the_file_is_there() {
        let fixture = tempfile::Builder::new()
            .prefix("relative-path-fixture-")
            .tempdir_in(".")
            .unwrap();
        let name = if cfg!(windows) { "tool.exe" } else { "tool" };
        let executable = fixture.path().join(name);
        std::fs::write(&executable, b"").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let relative = Path::new(".").join(fixture.path().file_name().unwrap());
        assert!(relative.join(name).is_file());

        let resolve = |entry: &Path| {
            let host = Host::from_variables([("PATH", entry.as_os_str())]);
            Resolver::new(&host).resolve(&["tool"])
        };

        assert_eq!(resolve(&relative), None);
        assert_eq!(resolve(Path::new(".")), None);
        let absolute = std::path::absolute(&relative).unwrap();
        assert!(resolve(&absolute).is_some());
    }

    #[test]
    fn the_search_path_for_children_drops_relative_entries() {
        let absolute = std::env::temp_dir();
        let joined = std::env::join_paths([Path::new("."), &absolute, Path::new("bin")]).unwrap();
        let host = Host::from_variables([("PATH", joined)]);

        let search_path = Resolver::new(&host).search_path().to_owned();

        assert_eq!(
            std::env::split_paths(&search_path).collect::<Vec<_>>(),
            [absolute]
        );
    }
}
