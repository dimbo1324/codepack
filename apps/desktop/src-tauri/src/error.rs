//! The one error type every `#[tauri::command]` rejects with.
//!
//! ## Why commands never return a bare string
//!
//! Tauri will happily serialize a `String` error, and the frontend would render it. But
//! a bare string has no shape, so every call site invents its own way to display it, and
//! nothing stops an error message from being built by `format!`-ing a value that came
//! out of a scanned file. This crate's whole purpose is keeping secrets out of places
//! they should not be, and an error surface is such a place — invariant I3 does not stop
//! at report files.
//!
//! [`CommandError`] therefore has a message, and its constructor routes it through the
//! same redaction the reports use. It may also carry a stable `code` (see [`code`]) naming
//! a refusal or a well-known failure: the frontend picks its own sentence by the code, in
//! the interface language, and shows the message only for a code it does not know or for
//! genuinely dynamic operating-system text. A process command's failure always carries a
//! code ([`ProcessCommandError`]), and its message goes the same way.

use homedeck_system::{ActionError, AutostartError};
use serde::Serialize;

/// A structured, already-redacted failure, matching `CommandError` in
/// `apps/desktop/ui/src/api/types/`.
#[derive(Debug, Clone, Serialize)]
pub struct CommandError {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<&'static str>,
}

/// The stable ids of [`CommandError::code`]. The frontend's `lib/commandErrors.ts` has a
/// sentence for every one, in both languages; a test on each side keeps the two lists equal.
pub mod code {
    pub const NO_PROJECT: &str = "no_project";
    pub const CANNOT_OPEN_PROJECT: &str = "cannot_open_project";
    pub const NOT_A_FOLDER: &str = "not_a_folder";
    pub const NO_FOLDER: &str = "no_folder";
    pub const NOT_ABSOLUTE: &str = "not_absolute";
    pub const NO_DESTINATION: &str = "no_destination";
    pub const NO_OUTPUT_FILE: &str = "no_output_file";
    pub const OUTPUT_NOT_ABSOLUTE: &str = "output_not_absolute";
    pub const OUTPUT_IS_FOLDER: &str = "output_is_folder";
    pub const OUTPUT_NOT_A_FILE: &str = "output_not_a_file";
    pub const OUTPUT_PARENT_NOT_A_FOLDER: &str = "output_parent_not_a_folder";
    pub const INSIDE_SOURCE: &str = "inside_source";
    pub const NO_RESULT: &str = "no_result";
    pub const RESULT_MISSING: &str = "result_missing";
    pub const NOT_OUR_EXPORT: &str = "not_our_export";
    pub const PROFILE_MISSING: &str = "profile_missing";
    pub const REPORT_MISSING: &str = "report_missing";
    pub const OUTSIDE_BUNDLE: &str = "outside_bundle";
    pub const UNKNOWN_AGENT: &str = "unknown_agent";
    pub const NO_KEY: &str = "no_key";
    pub const NO_MODELS: &str = "no_models";
    pub const UNKNOWN_PRESET: &str = "unknown_preset";
    pub const UNKNOWN_PROFILE: &str = "unknown_profile";
    pub const INVALID_PORT: &str = "invalid_port";
    pub const NO_DEFAULT_FOLDER: &str = "no_default_folder";
    pub const NO_WINDOW: &str = "no_window";
    pub const CANCELLED: &str = "cancelled";
    pub const NOT_FOUND: &str = "not_found";
    pub const PERMISSION_DENIED: &str = "permission_denied";
    pub const NO_APP_DIRECTORIES: &str = "no_app_directories";
    pub const INVALID_JSON: &str = "invalid_json";
    pub const RUN_NOT_FOUND: &str = "run_not_found";
    pub const RUNS_DIFFERENT_PROJECTS: &str = "runs_different_projects";
    pub const RUN_WITHOUT_SNAPSHOT: &str = "run_without_snapshot";
    pub const SINGLE_FILE_TOO_LARGE: &str = "single_file_too_large";

    /// Every code, for the test that pins the list the frontend mirrors.
    pub const ALL: &[&str] = &[
        NO_PROJECT,
        CANNOT_OPEN_PROJECT,
        NOT_A_FOLDER,
        NO_FOLDER,
        NOT_ABSOLUTE,
        NO_DESTINATION,
        NO_OUTPUT_FILE,
        OUTPUT_NOT_ABSOLUTE,
        OUTPUT_IS_FOLDER,
        OUTPUT_NOT_A_FILE,
        OUTPUT_PARENT_NOT_A_FOLDER,
        INSIDE_SOURCE,
        NO_RESULT,
        RESULT_MISSING,
        NOT_OUR_EXPORT,
        PROFILE_MISSING,
        REPORT_MISSING,
        OUTSIDE_BUNDLE,
        UNKNOWN_AGENT,
        NO_KEY,
        NO_MODELS,
        UNKNOWN_PRESET,
        UNKNOWN_PROFILE,
        INVALID_PORT,
        NO_DEFAULT_FOLDER,
        NO_WINDOW,
        CANCELLED,
        NOT_FOUND,
        PERMISSION_DENIED,
        NO_APP_DIRECTORIES,
        INVALID_JSON,
        RUN_NOT_FOUND,
        RUNS_DIFFERENT_PROJECTS,
        RUN_WITHOUT_SNAPSHOT,
        SINGLE_FILE_TOO_LARGE,
    ];
}

/// The code an I/O failure earns by its kind; any other kind stays uncoded, its message
/// being the operating system's own text.
pub fn io_code(error: &std::io::Error) -> Option<&'static str> {
    match error.kind() {
        std::io::ErrorKind::NotFound => Some(code::NOT_FOUND),
        std::io::ErrorKind::PermissionDenied => Some(code::PERMISSION_DENIED),
        _ => None,
    }
}

impl CommandError {
    /// Builds an error from anything displayable, redacting it on the way through.
    ///
    /// The redaction is not decoration. An I/O error names the path it failed on, and a
    /// path can be `…/config/.env`; a parse error can quote the line it choked on. Both
    /// reach the user's screen, and a screenshot of a crash is one of the most commonly
    /// shared artifacts there is.
    pub fn new(message: impl std::fmt::Display) -> Self {
        Self {
            message: homedeck_security::patterns::keyword::redacted_line(&message.to_string()),
            code: None,
        }
    }

    /// Like [`CommandError::new`], naming the refusal by a stable [`code`].
    pub fn coded(code: &'static str, message: impl std::fmt::Display) -> Self {
        Self {
            code: Some(code),
            ..Self::new(message)
        }
    }

    fn with_code(mut self, code: Option<&'static str>) -> Self {
        self.code = code;
        self
    }
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for CommandError {}

/// Every fallible command returns this, the process commands excepted.
pub type CommandResult<T> = std::result::Result<T, CommandError>;

/// The code of a failure that has no more specific one.
pub const OS_ERROR_CODE: &str = "os";

/// Why a process or autostart command failed: `code` is what the frontend picks its
/// sentence by.
///
/// The codes are [`ActionError::code`]'s and [`AutostartError::code`]'s, plus the two refusals the shell adds itself
/// ([`crate::commands::process::ALREADY_SUSPENDED`] and
/// [`crate::commands::process::NOT_SUSPENDED`]).
#[derive(Debug, Clone, Serialize)]
pub struct ProcessCommandError {
    pub code: String,
    pub message: String,
}

impl ProcessCommandError {
    pub fn new(code: &str, message: impl std::fmt::Display) -> Self {
        Self {
            code: code.to_string(),
            message: CommandError::new(message).message,
        }
    }
}

impl std::fmt::Display for ProcessCommandError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ProcessCommandError {}

impl From<ActionError> for ProcessCommandError {
    fn from(error: ActionError) -> Self {
        Self::new(error.code(), error)
    }
}

impl From<AutostartError> for ProcessCommandError {
    fn from(error: AutostartError) -> Self {
        Self::new(error.code(), error)
    }
}

impl From<tauri::Error> for ProcessCommandError {
    fn from(error: tauri::Error) -> Self {
        Self::new(OS_ERROR_CODE, error)
    }
}

macro_rules! from_error {
    ($($source:ty),+ $(,)?) => {
        $(
            impl From<$source> for CommandError {
                fn from(error: $source) -> Self {
                    Self::new(error)
                }
            }
        )+
    };
}

from_error!(
    homedeck_security::SecurityError,
    homedeck_storage::StorageError,
    homedeck_system::SystemError,
    serde_json::Error,
    tauri::Error,
);

impl From<std::io::Error> for CommandError {
    fn from(error: std::io::Error) -> Self {
        let code = io_code(&error);
        Self::new(error).with_code(code)
    }
}

impl From<homedeck_core::CoreError> for CommandError {
    fn from(error: homedeck_core::CoreError) -> Self {
        use homedeck_core::CoreError;
        let code = match &error {
            CoreError::Read { source, .. } | CoreError::Write { source, .. } => io_code(source),
            CoreError::NoAppDirectories => Some(code::NO_APP_DIRECTORIES),
            CoreError::InvalidJson { .. } => Some(code::INVALID_JSON),
        };
        Self::new(error).with_code(code)
    }
}

impl From<homedeck_scanner::ScannerError> for CommandError {
    fn from(error: homedeck_scanner::ScannerError) -> Self {
        let code = match &error {
            homedeck_scanner::ScannerError::Cancelled => Some(code::CANCELLED),
            _ => None,
        };
        Self::new(error).with_code(code)
    }
}

impl From<homedeck_engine::EngineError> for CommandError {
    fn from(error: homedeck_engine::EngineError) -> Self {
        use homedeck_engine::EngineError;
        let code = match &error {
            EngineError::OutputInsideSource { .. } => Some(code::INSIDE_SOURCE),
            EngineError::SingleFileTooLarge { .. } => Some(code::SINGLE_FILE_TOO_LARGE),
            EngineError::RunNotFound { .. } => Some(code::RUN_NOT_FOUND),
            EngineError::RunsFromDifferentProjects { .. } => Some(code::RUNS_DIFFERENT_PROJECTS),
            EngineError::RunWithoutSnapshot { .. } => Some(code::RUN_WITHOUT_SNAPSHOT),
            EngineError::Cancelled
            | EngineError::Scanner(homedeck_scanner::ScannerError::Cancelled)
            | EngineError::Security(homedeck_security::SecurityError::Cancelled) => {
                Some(code::CANCELLED)
            }
            EngineError::Io { source, .. } => io_code(source),
            _ => None,
        };
        Self::new(error).with_code(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_in_an_error_message_is_redacted_before_it_can_reach_the_screen() {
        // The realistic shape: an I/O failure that names the file, where the "file" is a
        // value someone pasted into a config. A crash screenshot is a shared artifact.
        let error = CommandError::new("failed to read API_KEY=sk-super-secret-value-here");
        assert!(
            !error.message.contains("sk-super-secret-value-here"),
            "secret survived into the error surface: {}",
            error.message
        );
        assert!(error.message.contains("<REDACTED>"));
    }

    #[test]
    fn an_ordinary_error_message_survives_intact() {
        // Over-redaction would make errors useless, so the common case must pass through.
        let error = CommandError::new("project directory does not exist");
        assert_eq!(error.message, "project directory does not exist");
    }

    #[test]
    fn the_serialized_shape_is_the_one_the_frontend_declares() {
        let json = serde_json::to_value(CommandError::new("boom")).unwrap();
        assert_eq!(json["message"], "boom");
        assert_eq!(json.as_object().unwrap().len(), 1);

        let coded = serde_json::to_value(CommandError::coded(code::NO_PROJECT, "boom")).unwrap();
        assert_eq!(coded["code"], "no_project");
        assert_eq!(coded["message"], "boom");
        assert_eq!(coded.as_object().unwrap().len(), 2);
    }

    #[test]
    fn every_code_is_snake_case_and_listed_once() {
        let mut seen = std::collections::HashSet::new();
        for id in code::ALL {
            assert!(
                !id.is_empty() && id.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                "{id}"
            );
            assert!(seen.insert(*id), "{id} listed twice");
        }
    }

    #[test]
    fn io_errors_earn_a_code_by_kind_and_unknown_kinds_stay_uncoded() {
        let denied: CommandError =
            std::io::Error::from(std::io::ErrorKind::PermissionDenied).into();
        assert_eq!(denied.code, Some("permission_denied"));
        let missing: CommandError = std::io::Error::from(std::io::ErrorKind::NotFound).into();
        assert_eq!(missing.code, Some("not_found"));
        let other: CommandError = std::io::Error::other("disk on fire").into();
        assert_eq!(other.code, None);
    }

    #[test]
    fn engine_refusals_carry_their_codes() {
        use homedeck_engine::EngineError;
        let cases: Vec<(EngineError, &str)> = vec![
            (
                EngineError::OutputInsideSource {
                    source_root: "a".into(),
                    output_root: "a/b".into(),
                },
                "inside_source",
            ),
            (EngineError::Cancelled, "cancelled"),
            (EngineError::RunNotFound { run_id: 3 }, "run_not_found"),
            (
                EngineError::RunsFromDifferentProjects {
                    base_run_id: 1,
                    target_run_id: 2,
                },
                "runs_different_projects",
            ),
            (
                EngineError::RunWithoutSnapshot { run_id: 4 },
                "run_without_snapshot",
            ),
            (
                EngineError::SingleFileTooLarge { limit: 5 },
                "single_file_too_large",
            ),
        ];
        for (error, expected) in cases {
            assert_eq!(CommandError::from(error).code, Some(expected));
        }
    }

    #[test]
    fn core_errors_carry_their_codes() {
        use homedeck_core::CoreError;
        assert_eq!(
            CommandError::from(CoreError::NoAppDirectories).code,
            Some("no_app_directories")
        );
        let read = CoreError::Read {
            path: "x".into(),
            source: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
        };
        assert_eq!(CommandError::from(read).code, Some("permission_denied"));
    }

    #[test]
    fn a_process_failure_carries_the_contract_code_and_message_only() {
        let error = ProcessCommandError::from(ActionError::IdentityChanged { pid: 41 });
        let json = serde_json::to_value(&error).unwrap();
        assert_eq!(json["code"], "identity_changed");
        assert_eq!(json["message"], "pid 41 now belongs to a different process");
        assert_eq!(json.as_object().unwrap().len(), 2);
    }

    #[test]
    fn an_elevated_refusal_reaches_the_frontend_with_its_code_and_reason() {
        let error = ProcessCommandError::from(ActionError::Elevated);
        assert_eq!(error.code, "elevated");
        assert_eq!(
            error.message,
            "homedeck is running as administrator; process actions are off"
        );
    }

    #[test]
    fn a_process_failure_message_is_redacted_too() {
        let error = ProcessCommandError::new(OS_ERROR_CODE, "TOKEN=abc123-not-for-the-screen");
        assert!(!error.message.contains("abc123-not-for-the-screen"));
    }

    #[test]
    fn io_errors_convert_and_are_redacted_on_the_way() {
        let io = std::io::Error::other("open failed for PASSWORD=hunter2placeholder");
        let error: CommandError = io.into();
        assert!(!error.message.contains("hunter2placeholder"));
    }
}
