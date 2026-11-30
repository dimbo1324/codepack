//! Module "Disk": the volumes, and one folder scan at a time reporting through events.
//!
//! The same shape as the single-file export: [`start_disk_scan`] registers the run in
//! [`AppState::runs`] and returns its id while a background thread walks. Progress
//! arrives as `disk:progress` and the outcome as exactly one `disk:finished`, a panic in
//! the walk included. What is counted and how is `homedeck-disk`'s; nothing here, or
//! there, changes a file.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;

use homedeck_core::CancellationToken;
use homedeck_disk::{DiskError, DiskReport, DiskScanOptions};
use homedeck_system::VolumeInfo;
use tauri::{AppHandle, Emitter, Runtime, State};

use crate::dto::{DiskFinishedEvent, DiskProgressEvent};
use crate::error::{CommandError, CommandResult, code};
use crate::state::{AppState, RunRegistry};

use super::blocking;

#[cfg(test)]
mod tests;

pub const PROGRESS_EVENT: &str = "disk:progress";
pub const FINISHED_EVENT: &str = "disk:finished";

const STOPPED_UNEXPECTEDLY: &str = "the disk scan stopped unexpectedly";

#[tauri::command]
pub async fn list_volumes() -> CommandResult<Vec<VolumeInfo>> {
    blocking(|| Ok(homedeck_system::list_volumes()?)).await
}

/// Starts a scan of `root` and returns its run id.
#[tauri::command]
pub fn start_disk_scan<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    root: String,
) -> CommandResult<String> {
    let root = validate_scan_root(&root)?;
    let progress_app = app.clone();
    Ok(spawn_disk_scan(
        state.runs.clone(),
        root,
        move |event| {
            let _ = progress_app.emit(PROGRESS_EVENT, event);
        },
        move |event| {
            let _ = app.emit(FINISHED_EVENT, event);
        },
    ))
}

/// Asks a running scan to stop. An unknown id is not an error: the scan may have
/// finished between the button and this call.
#[tauri::command]
pub fn cancel_disk_scan(state: State<'_, AppState>, run_id: String) -> CommandResult<()> {
    state.runs.cancel(&run_id);
    Ok(())
}

/// Refuses an obviously wrong folder by the call itself rather than by a later event.
///
/// The path is **not** canonicalized: that would resolve a link the scan is meant to
/// refuse, and on Windows rewrite every reported path into the `\\?\` spelling.
pub fn validate_scan_root(root: &str) -> CommandResult<PathBuf> {
    if root.trim().is_empty() {
        return Err(CommandError::coded(
            code::NO_FOLDER,
            "no folder to scan was given",
        ));
    }
    let path = PathBuf::from(root);
    if !path.is_absolute() {
        return Err(CommandError::coded(
            code::NOT_ABSOLUTE,
            format!("the folder to scan must be an absolute path: {root}"),
        ));
    }
    if !path.is_dir() {
        return Err(CommandError::coded(
            code::NOT_A_FOLDER,
            format!("not a folder: {root}"),
        ));
    }
    Ok(path)
}

/// Runs the scan on its own thread. `on_finished` is called exactly once, after the run
/// has left the registry.
///
/// Free of any `AppHandle` so tests drive a real run and see exactly the events the
/// webview would receive.
pub fn spawn_disk_scan(
    runs: Arc<RunRegistry>,
    root: PathBuf,
    on_progress: impl Fn(DiskProgressEvent) + Send + Sync + 'static,
    on_finished: impl FnOnce(DiskFinishedEvent) + Send + 'static,
) -> String {
    let (run_id, cancel) = runs.start();
    let thread_run_id = run_id.clone();
    std::thread::spawn(move || {
        let finished = finish_of(&thread_run_id, &cancel, || {
            homedeck_disk::scan(
                &root,
                &DiskScanOptions::default(),
                &|files_seen| {
                    on_progress(DiskProgressEvent {
                        run_id: thread_run_id.clone(),
                        files_seen,
                    });
                },
                &cancel,
            )
        });
        runs.finish(&thread_run_id);
        on_finished(finished);
    });
    run_id
}

/// The one `disk:finished` payload of a run, whatever `scan` does.
fn finish_of(
    run_id: &str,
    cancel: &CancellationToken,
    scan: impl FnOnce() -> Result<DiskReport, DiskError>,
) -> DiskFinishedEvent {
    let mut finished = DiskFinishedEvent {
        run_id: run_id.to_string(),
        ok: false,
        cancelled: false,
        error: None,
        error_code: None,
        report: None,
    };
    // Unwind safety: nothing the closure touched is used again after a panic.
    match catch_unwind(AssertUnwindSafe(scan)) {
        Ok(Ok(report)) => {
            finished.ok = true;
            finished.report = Some(report);
        }
        Ok(Err(error)) if matches!(error, DiskError::Cancelled) || cancel.is_cancelled() => {
            finished.cancelled = true;
        }
        Ok(Err(error)) => {
            let error = CommandError::from(error);
            finished.error = Some(error.message);
            finished.error_code = error.code;
        }
        Err(_) => {
            finished.error = Some(STOPPED_UNEXPECTEDLY.to_string());
            finished.error_code = Some(code::STOPPED_UNEXPECTEDLY);
        }
    }
    finished
}
