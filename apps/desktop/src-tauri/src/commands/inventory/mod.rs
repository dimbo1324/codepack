//! Module "Inventory": a read-only record of this computer, made before a reinstall or a
//! move to a new one, run one at a time with events.
//!
//! The same shape as the disk scan: [`start_inventory`] registers the run in
//! [`AppState::runs`] and returns its id while a background thread works. Progress
//! arrives as `inventory:progress` and the outcome as exactly one `inventory:finished`,
//! a panic included. What is collected, and where secrets may go, is
//! `homedeck-inventory`'s; the questions and their one-minute countdown are the screen's.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use homedeck_core::CancellationToken;
use homedeck_inventory::{InventoryError, InventoryOptions, InventoryPlan, InventoryReport};
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use crate::dto::{InventoryFinishedEvent, InventoryProgressEvent};
use crate::error::{CommandError, CommandResult};
use crate::state::{AppState, RunRegistry};

use super::blocking;
use super::destinations::choose_save_dir;

#[cfg(test)]
mod tests;

pub const PROGRESS_EVENT: &str = "inventory:progress";
pub const FINISHED_EVENT: &str = "inventory:finished";

const STOPPED_UNEXPECTEDLY: &str = "the inventory stopped unexpectedly";

/// What this machine's run asks and covers, without running anything.
#[tauri::command]
pub async fn inventory_plan() -> CommandResult<InventoryPlan> {
    blocking(|| Ok::<_, CommandError>(homedeck_inventory::plan())).await
}

/// Starts a run with the answers in `options` and returns its run id.
#[tauri::command]
pub fn start_inventory<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    mut options: InventoryOptions,
) -> CommandResult<String> {
    if options.destination.is_none() {
        let resolver = app.path();
        options.destination = choose_save_dir(
            resolver.desktop_dir().ok(),
            homedeck_core::desktop_dir,
            resolver.home_dir().ok(),
        );
    }
    validate_destination(options.destination.as_deref())?;
    let progress_app = app.clone();
    Ok(spawn_inventory(
        state.runs.clone(),
        options,
        move |event| {
            let _ = progress_app.emit(PROGRESS_EVENT, event);
        },
        move |event| {
            let _ = app.emit(FINISHED_EVENT, event);
        },
    ))
}

/// Asks a running inventory to stop. An unknown id is not an error: the run may have
/// finished between the button and this call.
#[tauri::command]
pub fn cancel_inventory(state: State<'_, AppState>, run_id: String) -> CommandResult<()> {
    state.runs.cancel(&run_id);
    Ok(())
}

/// Refuses a destination that is not an absolute path by the call itself. Whether it may
/// be written to is the engine's to decide, with the reason.
pub fn validate_destination(destination: Option<&std::path::Path>) -> CommandResult<()> {
    match destination {
        Some(path) if !path.is_absolute() => Err(CommandError::new(format!(
            "the destination must be an absolute path: {}",
            path.display()
        ))),
        Some(_) => Ok(()),
        None => Err(CommandError::new(
            "cannot determine a folder to save the inventory into",
        )),
    }
}

/// Runs the inventory on its own thread. `on_finished` is called exactly once, after the
/// run has left the registry.
///
/// Free of any `AppHandle` so tests drive a real run and see exactly the events the
/// webview would receive.
pub fn spawn_inventory(
    runs: Arc<RunRegistry>,
    options: InventoryOptions,
    on_progress: impl Fn(InventoryProgressEvent) + Send + Sync + 'static,
    on_finished: impl FnOnce(InventoryFinishedEvent) + Send + 'static,
) -> String {
    let (run_id, cancel) = runs.start();
    let thread_run_id = run_id.clone();
    std::thread::spawn(move || {
        let finished = finish_of(&thread_run_id, &cancel, || {
            homedeck_inventory::run(&options, &cancel, &|progress| {
                on_progress(InventoryProgressEvent {
                    run_id: thread_run_id.clone(),
                    progress,
                });
            })
        });
        runs.finish(&thread_run_id);
        on_finished(finished);
    });
    run_id
}

/// The one `inventory:finished` payload of a run, whatever the run does.
fn finish_of(
    run_id: &str,
    cancel: &CancellationToken,
    run: impl FnOnce() -> Result<InventoryReport, InventoryError>,
) -> InventoryFinishedEvent {
    let mut finished = InventoryFinishedEvent {
        run_id: run_id.to_string(),
        ok: false,
        cancelled: false,
        error: None,
        result: None,
    };
    // Unwind safety: nothing the closure touched is used again after a panic.
    match catch_unwind(AssertUnwindSafe(run)) {
        Ok(Ok(report)) => {
            finished.ok = true;
            finished.cancelled = report.cancelled || cancel.is_cancelled();
            finished.result = Some(report);
        }
        Ok(Err(error)) => finished.error = Some(CommandError::new(error).message),
        Err(_) => finished.error = Some(STOPPED_UNEXPECTEDLY.to_string()),
    }
    finished
}

/// Where a destination the engine will create things in is, for a test.
#[cfg(test)]
pub(crate) fn temp_destination() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    (dir, path)
}
