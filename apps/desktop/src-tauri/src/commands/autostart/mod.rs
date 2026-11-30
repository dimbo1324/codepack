//! Module "Autostart": what the system starts on its own, and switching an entry off or
//! on.
//!
//! `homedeck-system` returns each command exactly as configured, and a configured command
//! line is a common home for a token or a password. Nothing leaves this module before
//! [`redacted`] has been over it (invariant I3).
//!
//! What may be switched is decided by `homedeck-system`: [`homedeck_system::verify_autostart`]
//! is the only route to a change, and it refuses system-wide entries, entries that
//! changed since they were listed, and everything while homedeck itself is elevated. This
//! layer records every attempt in the activity log.

use homedeck_core::{LogEvent, LogLevel, ProgressEvent};
use homedeck_engine::LogSink;
use homedeck_security::command_line::{redact_command_line, redact_label};
use homedeck_system::{AutostartChange, AutostartEntry, AutostartError, AutostartRef};
use serde::Serialize;

use crate::error::{CommandResult, ProcessCommandError};

use super::blocking;

/// The identifier a startup change carries in the activity log, where an export has its
/// run.
const LOG_RUN_ID: &str = "system";

#[tauri::command]
pub async fn list_autostart() -> CommandResult<Vec<AutostartEntry>> {
    blocking(|| Ok(redacted(homedeck_system::list_autostart()?))).await
}

/// What a switch did, as it may be shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AutostartToggleReport {
    pub name: String,
    pub enabled: bool,
    /// `false` when the entry was in that state already.
    pub changed: bool,
}

/// Switches one entry off or on. The entry is read again and must still be the one the
/// user saw; the entry itself is never deleted, so the opposite call undoes this one.
#[tauri::command]
pub async fn set_autostart_enabled(
    entry_ref: AutostartRef,
    enabled: bool,
) -> Result<AutostartToggleReport, ProcessCommandError> {
    blocking(move || {
        toggle(
            &entry_ref,
            enabled,
            |reference, enabled| homedeck_system::verify_autostart(reference)?.set_enabled(enabled),
            crate::commands::open_activity_log(),
        )
    })
    .await
}

fn toggle(
    reference: &AutostartRef,
    enabled: bool,
    perform: impl FnOnce(&AutostartRef, bool) -> Result<AutostartChange, AutostartError>,
    activity_log: Option<LogSink>,
) -> Result<AutostartToggleReport, ProcessCommandError> {
    let result = perform(reference, enabled);
    record(activity_log, reference, enabled, &result);
    let change = result?;
    Ok(AutostartToggleReport {
        name: redact_label(&change.name),
        enabled: change.enabled,
        changed: change.changed,
    })
}

/// One activity-log line per attempt. [`LogSink`] redacts it (invariant I3); the name is
/// quoted so that one holding a line break cannot forge a second entry, and a refusal
/// names the entry by its source only, since none was matched.
fn record(
    sink: Option<LogSink>,
    reference: &AutostartRef,
    enabled: bool,
    result: &Result<AutostartChange, AutostartError>,
) {
    let Some(sink) = sink else {
        return;
    };
    let what = if enabled { "enable" } else { "disable" };
    let (level, subject, outcome) = match result {
        Ok(change) => (
            LogLevel::Info,
            format!(
                "source {}, name {:?}",
                change.source,
                redact_label(&change.name)
            ),
            if change.changed {
                "ok".to_string()
            } else {
                "ok (already in that state)".to_string()
            },
        ),
        Err(error) => (
            LogLevel::Warn,
            format!("source {}", reference.source),
            format!("failed ({})", error.code()),
        ),
    };
    let message = format!("autostart {what}: {subject}, outcome {outcome}");
    sink.record(LOG_RUN_ID, &ProgressEvent::Log(LogEvent { level, message }));
}

/// The entries as they may be shown.
pub fn redacted(entries: Vec<AutostartEntry>) -> Vec<AutostartEntry> {
    entries
        .into_iter()
        .map(|entry| AutostartEntry {
            name: redact_label(&entry.name),
            command: redact_command_line(&entry.command),
            location: redact_label(&entry.location),
            ..entry
        })
        .collect()
}

#[cfg(test)]
mod tests;
