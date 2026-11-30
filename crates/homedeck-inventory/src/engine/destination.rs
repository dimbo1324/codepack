use std::fs;
use std::path::{Path, PathBuf};

use homedeck_core::time::UtcDateTime;
use homedeck_core::{canonicalize_existing, desktop_dir, validate_destination_outside};

use crate::error::{InventoryError, Result};
use crate::sources::UserDirs;

pub(crate) const FOLDER_PREFIX: &str = "homedeck-inventory";

/// `homedeck-inventory_<HOST>_<YYYY-MM-DD_HH-MM-SS>`, the time in UTC.
pub(crate) fn folder_name(host: &str, at: &UtcDateTime) -> String {
    format!(
        "{FOLDER_PREFIX}_{host}_{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
        at.year, at.month, at.day, at.hour, at.minute, at.second
    )
}

/// The folder the result folder goes in: the one asked for, else the Desktop. Refused
/// when it is inside a folder this run reads from.
pub(crate) fn parent_for(requested: Option<&Path>, dirs: Option<&UserDirs>) -> Result<PathBuf> {
    let parent = match requested {
        Some(path) => path.to_path_buf(),
        None => desktop_dir().ok_or(InventoryError::NoDestination)?,
    };
    if let Some(dirs) = dirs {
        for protected in dirs.protected() {
            if validate_destination_outside(&protected, &parent).is_err() {
                return Err(InventoryError::Destination {
                    path: parent,
                    reason: format!(
                        "it is inside {}, which the inventory reads from",
                        protected.display()
                    ),
                });
            }
        }
    }
    fs::create_dir_all(&parent).map_err(|source| InventoryError::Write {
        path: parent.clone(),
        source,
    })?;
    // Without the `\\?\` prefix a Windows canonical path would carry into every message.
    canonicalize_existing(&parent).map_err(|source| InventoryError::Write {
        path: parent,
        source,
    })
}

/// Creates the result folder under `parent`, with `_2`, `_3`… added when the name is
/// taken, so a second run in the same second never writes into the first.
pub(crate) fn create_result_folder(parent: &Path, name: &str) -> Result<PathBuf> {
    for attempt in 1..=100u32 {
        let candidate = if attempt == 1 {
            parent.join(name)
        } else {
            parent.join(format!("{name}_{attempt}"))
        };
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(source) => {
                return Err(InventoryError::Write {
                    path: candidate,
                    source,
                });
            }
        }
    }
    Err(InventoryError::Destination {
        path: parent.to_path_buf(),
        reason: "every numbered name for this run's folder is taken".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_name_carries_host_and_second() {
        let at = UtcDateTime::from_unix_seconds(1_800_000_000);
        assert_eq!(
            folder_name("DESK-1", &at),
            "homedeck-inventory_DESK-1_2027-01-15_08-00-00"
        );
    }

    #[test]
    fn a_taken_name_gets_a_number_instead_of_being_reused() {
        let dir = tempfile::tempdir().unwrap();
        let first = create_result_folder(dir.path(), "run").unwrap();
        let second = create_result_folder(dir.path(), "run").unwrap();
        assert_ne!(first, second);
        assert!(second.ends_with("run_2"));
    }

    #[test]
    fn a_destination_inside_a_folder_that_is_read_is_refused() {
        let home = tempfile::tempdir().unwrap();
        let ssh = home.path().join(".ssh");
        fs::create_dir_all(&ssh).unwrap();
        let dirs = UserDirs::under(crate::os::Os::Linux, home.path().to_path_buf(), |_| None);

        let refused = parent_for(Some(&ssh.join("backup")), Some(&dirs));
        assert!(
            matches!(refused, Err(InventoryError::Destination { .. })),
            "{refused:?}"
        );
        assert!(!ssh.join("backup").exists(), "nothing may be created first");

        let fine = parent_for(Some(&home.path().join("Desktop")), Some(&dirs));
        assert!(fine.is_ok(), "{fine:?}");
    }
}
