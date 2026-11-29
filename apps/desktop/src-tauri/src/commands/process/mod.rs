//! Changing a process, on the user's word: the commands of module "System" that do not
//! only read.
//!
//! What may be touched is decided by `homedeck-system`: [`homedeck_system::verify_target`]
//! is the only route to an action, and it refuses system processes, other users'
//! processes and homedeck's own family. This layer adds what only the running application
//! can know, which is what *it* changed ([`control`]), and records every action in the
//! activity log. All of it runs on the blocking pool.

pub mod control;

use homedeck_system::{ProcessAction, ProcessIdentity};
use tauri::State;

use crate::error::ProcessCommandError;
use crate::state::AppState;

use super::blocking;

pub use control::{
    ALREADY_SUSPENDED, KillTreeReport, ManagedProcess, NOT_SUSPENDED, ProcessActionReport,
    ProcessControl, ProcessFailure, ResumePolicy,
};

pub type ProcessResult<T> = Result<T, ProcessCommandError>;

#[tauri::command]
pub async fn process_action(
    state: State<'_, AppState>,
    pid: u32,
    started_at_ms: u64,
    action: ProcessAction,
) -> ProcessResult<ProcessActionReport> {
    let control = state.processes.clone();
    let identity = ProcessIdentity { pid, started_at_ms };
    blocking(move || control.perform(identity, action)).await
}

/// Ends a process and its descendants, descendants first. A process that cannot be ended
/// is reported and the rest are still attempted.
#[tauri::command]
pub async fn kill_process_tree(
    state: State<'_, AppState>,
    pid: u32,
    started_at_ms: u64,
) -> ProcessResult<KillTreeReport> {
    let control = state.processes.clone();
    let identity = ProcessIdentity { pid, started_at_ms };
    blocking(move || control.kill_tree(identity)).await
}

#[tauri::command]
pub async fn process_is_running(pid: u32, started_at_ms: u64) -> ProcessResult<bool> {
    let identity = ProcessIdentity { pid, started_at_ms };
    blocking(move || Ok(homedeck_system::is_running(identity))).await
}

/// What homedeck changed and has not undone, for processes that are still running.
#[tauri::command]
pub async fn managed_processes(state: State<'_, AppState>) -> ProcessResult<Vec<ManagedProcess>> {
    let control = state.processes.clone();
    blocking(move || Ok(control.managed())).await
}
