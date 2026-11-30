//! Where things are saved by default, and which archive writers this machine has.
//!
//! The Desktop is the default destination for every save — an export, a single-file
//! dump, a sterile copy. It is only a default: the user can always pick another folder,
//! and the chosen path is validated by the command that writes to it.

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::dto::ArchiveCapabilities;
use crate::error::{CommandError, CommandResult, code};

/// The user's Desktop, for pre-filling every destination field.
///
/// The platform's own known-folder lookup comes first (it honours a redirected
/// Desktop), then the environment-based resolver the CLI uses, then the home directory.
#[tauri::command]
pub fn default_save_dir(app: AppHandle) -> CommandResult<String> {
    let resolver = app.path();
    choose_save_dir(
        resolver.desktop_dir().ok(),
        homedeck_core::desktop_dir,
        resolver.home_dir().ok(),
    )
    .map(|path| homedeck_core::display_path(&path))
    .ok_or_else(|| {
        CommandError::coded(
            code::NO_DEFAULT_FOLDER,
            "cannot determine a default folder to save into",
        )
    })
}

/// The fallback chain behind [`default_save_dir`], with the platform's answers passed
/// in so it can be tested without a running application.
///
/// A platform Desktop that does not exist on disk is skipped: an OS can name a known
/// folder the user deleted, and pre-filling a path that is not there would make the
/// first save fail. `env_desktop` is only consulted when the platform answer is unusable;
/// it already falls back to the home directory itself.
pub fn choose_save_dir(
    platform_desktop: Option<PathBuf>,
    env_desktop: impl FnOnce() -> Option<PathBuf>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    platform_desktop
        .filter(|path| path.is_dir())
        .or_else(env_desktop)
        .or(home)
}

/// What the archive-format picker may offer.
#[tauri::command]
pub fn archive_capabilities() -> ArchiveCapabilities {
    ArchiveCapabilities {
        rar_tool: homedeck_archive::RarAvailability::detect()
            .tool
            .map(|tool| homedeck_core::display_path(&tool)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_existing_platform_desktop_wins() {
        let desktop = tempfile::tempdir().unwrap();
        let chosen = choose_save_dir(
            Some(desktop.path().to_path_buf()),
            || panic!("the environment resolver must not be consulted"),
            Some(PathBuf::from("home")),
        );
        assert_eq!(chosen.as_deref(), Some(desktop.path()));
    }

    #[test]
    fn a_missing_platform_desktop_falls_back_to_the_environment_resolver() {
        let root = tempfile::tempdir().unwrap();
        let env_desktop = root.path().join("EnvDesktop");
        let chosen = choose_save_dir(
            Some(root.path().join("does-not-exist")),
            || Some(env_desktop.clone()),
            Some(root.path().to_path_buf()),
        );
        assert_eq!(chosen, Some(env_desktop));
    }

    #[test]
    fn no_platform_answer_falls_back_to_the_environment_resolver() {
        let chosen = choose_save_dir(
            None,
            || Some(PathBuf::from("env-desktop")),
            Some(PathBuf::from("home")),
        );
        assert_eq!(chosen, Some(PathBuf::from("env-desktop")));
    }

    #[test]
    fn the_home_directory_is_the_last_resort() {
        let chosen = choose_save_dir(None, || None, Some(PathBuf::from("home")));
        assert_eq!(chosen, Some(PathBuf::from("home")));
    }

    #[test]
    fn nothing_resolvable_yields_nothing() {
        assert_eq!(choose_save_dir(None, || None, None), None);
    }

    #[test]
    fn archive_capabilities_serialize_as_one_nullable_field() {
        let detected = archive_capabilities();
        let json = serde_json::to_value(&detected).unwrap();
        let object = json.as_object().unwrap();
        assert_eq!(object.len(), 1);
        match &detected.rar_tool {
            Some(tool) => assert_eq!(object["rar_tool"], tool.as_str()),
            None => assert!(object["rar_tool"].is_null()),
        }

        let absent = serde_json::to_value(ArchiveCapabilities { rar_tool: None }).unwrap();
        assert!(absent["rar_tool"].is_null());
        let present = serde_json::to_value(ArchiveCapabilities {
            rar_tool: Some("C:/Program Files/WinRAR/Rar.exe".to_string()),
        })
        .unwrap();
        assert_eq!(present["rar_tool"], "C:/Program Files/WinRAR/Rar.exe");
    }
}
