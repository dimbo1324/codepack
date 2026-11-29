//! Module "Autostart": what the system starts on its own. Read only.
//!
//! `codepack-system` returns each command exactly as configured, and a configured command
//! line is a common home for a token or a password. Nothing leaves this module before
//! [`redact`] has been over it (invariant I3).

mod redact;

use codepack_system::AutostartEntry;

use crate::error::CommandResult;

use super::blocking;

#[tauri::command]
pub async fn list_autostart() -> CommandResult<Vec<AutostartEntry>> {
    blocking(|| Ok(redacted(codepack_system::list_autostart()?))).await
}

/// The entries as they may be shown.
pub fn redacted(entries: Vec<AutostartEntry>) -> Vec<AutostartEntry> {
    entries
        .into_iter()
        .map(|entry| AutostartEntry {
            name: redact::label(&entry.name),
            command: redact::command(&entry.command),
            location: redact::label(&entry.location),
            source: entry.source,
            scope: entry.scope,
            enabled: entry.enabled,
        })
        .collect()
}

#[cfg(test)]
mod tests;
