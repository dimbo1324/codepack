//! Module "Autostart": what the system starts on its own. Read only.
//!
//! `homedeck-system` returns each command exactly as configured, and a configured command
//! line is a common home for a token or a password. Nothing leaves this module before
//! [`redacted`] has been over it (invariant I3).

use homedeck_security::command_line::{redact_command_line, redact_label};
use homedeck_system::AutostartEntry;

use crate::error::CommandResult;

use super::blocking;

#[tauri::command]
pub async fn list_autostart() -> CommandResult<Vec<AutostartEntry>> {
    blocking(|| Ok(redacted(homedeck_system::list_autostart()?))).await
}

/// The entries as they may be shown.
pub fn redacted(entries: Vec<AutostartEntry>) -> Vec<AutostartEntry> {
    entries
        .into_iter()
        .map(|entry| AutostartEntry {
            name: redact_label(&entry.name),
            command: redact_command_line(&entry.command),
            location: redact_label(&entry.location),
            source: entry.source,
            scope: entry.scope,
            enabled: entry.enabled,
        })
        .collect()
}

#[cfg(test)]
mod tests;
