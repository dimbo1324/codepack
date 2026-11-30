//! Showing the user what the app just saved.
//!
//! Every command that writes a file *for the user* — an export bundle, a single-file
//! export, a sterile copy, an exported settings file — ends by calling [`after_save`].
//! A new feature that saves something does the same, from the thread that did the
//! writing, once the write has succeeded:
//!
//! ```ignore
//! commands::reveal::after_save(&saved_path, &config);
//! ```
//!
//! `config` is the configuration the run used, or the saved global settings when the
//! command has none of its own (`homedeck_core::config::load`). The call does nothing
//! when `Config::open_folder_after_save` is off, selects a file in the OS file manager,
//! opens a folder itself, and never fails: a file manager that cannot be reached is
//! logged to the activity log and the save stays a success. The CLI never calls this.

use std::path::{Path, PathBuf};

use homedeck_core::config::Config;
use homedeck_core::{LogEvent, LogLevel, ProgressEvent};

const LOG_RUN_ID: &str = "reveal";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Target {
    SelectFile(PathBuf),
    OpenFolder(PathBuf),
}

/// Shows `saved` in the OS file manager unless the user turned that off. Returns whether
/// the file manager was asked to, which is `false` when the setting is off and also when
/// the request failed.
pub fn after_save(saved: &Path, config: &Config) -> bool {
    let reached = after_save_with(saved, config, |target| match target {
        Target::SelectFile(file) => {
            tauri_plugin_opener::reveal_item_in_dir(file).map_err(|error| error.to_string())
        }
        Target::OpenFolder(folder) => {
            tauri_plugin_opener::open_path(folder.display().to_string(), None::<&str>)
                .map_err(|error| error.to_string())
        }
    });
    match reached {
        Ok(asked) => asked,
        Err(message) => {
            log_failure(config, &message);
            false
        }
    }
}

fn after_save_with(
    saved: &Path,
    config: &Config,
    show: impl FnOnce(Target) -> Result<(), String>,
) -> Result<bool, String> {
    if !config.open_folder_after_save {
        return Ok(false);
    }
    let target = if saved.is_dir() {
        Target::OpenFolder(saved.to_path_buf())
    } else {
        Target::SelectFile(saved.to_path_buf())
    };
    show(target).map(|()| true)
}

fn log_failure(config: &Config, message: &str) {
    if let Some(sink) = super::open_log_sink(config) {
        sink.record(
            LOG_RUN_ID,
            &ProgressEvent::Log(LogEvent {
                level: LogLevel::Warn,
                message: format!("could not open the folder after saving: {message}"),
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    fn config(open: bool) -> Config {
        Config {
            open_folder_after_save: open,
            ..Config::default()
        }
    }

    #[test]
    fn a_saved_file_is_selected_in_the_file_manager_when_the_setting_is_on() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("bundle.zip");
        std::fs::write(&file, b"x").unwrap();
        let seen = RefCell::new(None);

        let asked = after_save_with(&file, &config(true), |target| {
            *seen.borrow_mut() = Some(target);
            Ok(())
        });

        assert_eq!(asked, Ok(true));
        assert_eq!(*seen.borrow(), Some(Target::SelectFile(file.clone())));
    }

    #[test]
    fn a_saved_folder_is_opened_itself() {
        let dir = tempfile::tempdir().unwrap();
        let seen = RefCell::new(None);

        let asked = after_save_with(dir.path(), &config(true), |target| {
            *seen.borrow_mut() = Some(target);
            Ok(())
        });

        assert_eq!(asked, Ok(true));
        assert_eq!(
            *seen.borrow(),
            Some(Target::OpenFolder(dir.path().to_path_buf()))
        );
    }

    #[test]
    fn nothing_is_opened_when_the_setting_is_off() {
        let dir = tempfile::tempdir().unwrap();
        let called = RefCell::new(false);

        let asked = after_save_with(dir.path(), &config(false), |_| {
            *called.borrow_mut() = true;
            Ok(())
        });

        assert_eq!(asked, Ok(false));
        assert!(!*called.borrow(), "the file manager must not be touched");
    }

    #[test]
    fn a_file_manager_failure_comes_back_as_a_message_and_not_a_panic() {
        let dir = tempfile::tempdir().unwrap();

        let asked = after_save_with(dir.path(), &config(true), |_| Err("no shell".to_string()));

        assert_eq!(asked, Err("no shell".to_string()));
    }

    #[test]
    fn after_save_returns_false_without_touching_anything_when_off() {
        let dir = tempfile::tempdir().unwrap();

        assert!(!after_save(dir.path(), &config(false)));
    }
}
