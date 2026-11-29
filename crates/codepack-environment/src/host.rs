use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::{Path, PathBuf};

const PATH_VARIABLE: &str = "PATH";

/// The environment being inspected, injectable so nothing has to depend on the machine
/// it runs on.
#[derive(Clone, Default)]
pub struct Host {
    variables: Vec<(OsString, OsString)>,
}

impl Host {
    /// This process's own environment.
    pub fn current() -> Self {
        Self {
            variables: std::env::vars_os().collect(),
        }
    }

    pub fn from_variables<K, V>(variables: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<OsString>,
        V: Into<OsString>,
    {
        Self {
            variables: variables
                .into_iter()
                .map(|(name, value)| (name.into(), value.into()))
                .collect(),
        }
    }

    pub(crate) fn variables(&self) -> impl Iterator<Item = (&OsStr, &OsStr)> {
        self.variables
            .iter()
            .map(|(name, value)| (name.as_os_str(), value.as_os_str()))
    }

    /// Names are case-insensitive on Windows, where `PATH` is usually spelled `Path`.
    pub(crate) fn variable(&self, wanted: &str) -> Option<&OsStr> {
        self.variables()
            .find(|(name, _)| {
                if cfg!(windows) {
                    name.eq_ignore_ascii_case(wanted)
                } else {
                    *name == OsStr::new(wanted)
                }
            })
            .map(|(_, value)| value)
    }

    /// The non-empty entries of `PATH`, in order.
    pub(crate) fn path_entries(&self) -> Vec<PathBuf> {
        self.variable(PATH_VARIABLE)
            .map(|value| {
                std::env::split_paths(value)
                    .filter(|entry| !entry.as_os_str().is_empty())
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// Values are secrets until proven otherwise, so only their number is printable.
impl fmt::Debug for Host {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Host")
            .field("variables", &self.variables.len())
            .finish_non_exhaustive()
    }
}

/// Whether a `PATH` entry names a fixed place on this machine. A relative entry would
/// resolve against whatever directory the process happens to be in, and a network share
/// would turn a lookup into network traffic (invariant I1).
pub(crate) fn is_local_absolute(path: &Path) -> bool {
    path.is_absolute() && is_on_local_drive(path)
}

#[cfg(windows)]
fn is_on_local_drive(path: &Path) -> bool {
    use std::path::{Component, Prefix};

    matches!(
        path.components().next(),
        Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
    )
}

#[cfg(not(windows))]
fn is_on_local_drive(_path: &Path) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_carries_no_name_or_value() {
        let host = Host::from_variables([("API_TOKEN", "do-not-print")]);

        let printed = format!("{host:?}");

        assert!(!printed.contains("do-not-print"), "{printed}");
        assert!(!printed.contains("API_TOKEN"), "{printed}");
    }

    #[test]
    fn path_lookup_follows_the_platform_case_rule() {
        let host = Host::from_variables([("Path", "somewhere")]);

        assert_eq!(host.path_entries().len(), usize::from(cfg!(windows)));
    }

    #[test]
    fn relative_entries_are_never_local_absolute() {
        for relative in [".", "..", "bin", "./bin", ""] {
            assert!(!is_local_absolute(Path::new(relative)), "{relative}");
        }
        assert!(is_local_absolute(&std::env::temp_dir()));
    }

    #[cfg(windows)]
    #[test]
    fn half_rooted_and_network_paths_are_rejected_on_windows() {
        for path in [
            r"\tools",
            r"C:tools",
            r"\\server\share\bin",
            r"\\?\UNC\server\share",
            r"\\.\pipe\x",
        ] {
            assert!(!is_local_absolute(Path::new(path)), "{path}");
        }
        assert!(is_local_absolute(Path::new(r"C:\tools")));
        assert!(is_local_absolute(Path::new(r"\\?\C:\tools")));
    }
}
