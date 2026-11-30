//! Running an export, and cancelling one. Reading a finished one back is [`reports`]'s.
//!
//! ## Why this is not a blocking command
//!
//! An export on a real project takes seconds to minutes. A `#[tauri::command]` that ran
//! it inline would hold the IPC call open for that whole time, and the window would have
//! no way to show progress or offer a cancel button — the two things this stage exists
//! to provide. So [`start_export`] returns a run id immediately and the work happens on
//! a background thread, reporting through `export:progress` and `export:finished`
//! events.
//!
//! The run id is minted before the thread starts, so the UI can cancel an export that
//! has not reached its first step yet.

use std::collections::HashMap;

use homedeck_core::config::Config;
use homedeck_core::{ProgressEvent, progress_channel};
use tauri::{AppHandle, Emitter, State};

use crate::dto::{ExportFinishedEvent, ExportProgressEvent, ExportReport};
use crate::error::CommandResult;
use crate::state::AppState;

use super::{open_database, resolve_project_root};

mod bundle;
pub mod reports;
#[cfg(test)]
mod tests;

pub(crate) use bundle::{extracted_bundle_dir_at, migrate_and_sweep_extraction_cache};
pub use reports::read_project_profile_at;

#[cfg(test)]
use bundle::{
    BYTES_PER_MEBIBYTE, EXTRACTION_CACHE_RETENTION_DAYS, EXTRACTION_CACHE_TOTAL_CAP_MB,
    extraction_cache_root, extraction_dir_for, sweep_extraction_cache,
};
#[cfg(test)]
use reports::{find_in_bundle, open_bundle_report};

/// Event names, in one place so the frontend's API client has exactly one thing to
/// match against.
pub const PROGRESS_EVENT: &str = "export:progress";
pub const FINISHED_EVENT: &str = "export:finished";

/// Starts an export and returns its run id.
///
/// `out_dir` is where the bundle is written. It is a parameter rather than a fixed
/// location because legacy always wrote to the Desktop, which is the wrong default for
/// a tool people run on work machines; the UI asks, and the answer travels here.
#[tauri::command]
pub fn start_export(
    app: AppHandle,
    state: State<'_, AppState>,
    project_root: String,
    out_dir: String,
    config: Config,
    file_overrides: HashMap<String, bool>,
) -> CommandResult<String> {
    let root = resolve_project_root(&project_root)?;
    let output_root = resolve_project_root(&out_dir)?;

    let (run_id, cancel) = state.runs.start();
    let runs = state.runs.clone();
    let thread_run_id = run_id.clone();

    // The progress channel is drained on its own thread rather than in the export
    // thread: `run_export` sends into it synchronously, and a full unbounded channel
    // never blocks, but forwarding to the webview from inside the export loop would
    // interleave IPC latency with pipeline work.
    let (sender, receiver) = progress_channel();
    let forward_app = app.clone();
    let forward_run_id = run_id.clone();
    // The application's own activity log (audit 2026-09-07, G-1): the same narration
    // the webview already shows, kept after the window closes or the run scrolls out
    // of view. `None` when the log directory could not be opened — logging must never
    // be why an export fails. Reuses this run's own `run_id` (already what
    // distinguishes two concurrent exports, P-6, in `AppState`) rather than inventing
    // a second identifier.
    let log_sink = super::open_log_sink(&config);
    let log_run_id = run_id.clone();
    std::thread::spawn(move || {
        for event in receiver {
            if let Some(sink) = &log_sink {
                sink.record(&log_run_id, &event);
            }
            let payload = match event {
                ProgressEvent::Log(log) => ExportProgressEvent {
                    run_id: forward_run_id.clone(),
                    message: Some(log.message),
                    step: None,
                    step_finished: false,
                },
                ProgressEvent::StepStarted { step } => ExportProgressEvent {
                    run_id: forward_run_id.clone(),
                    message: None,
                    step: Some(step),
                    step_finished: false,
                },
                ProgressEvent::StepFinished { step } => ExportProgressEvent {
                    run_id: forward_run_id.clone(),
                    message: None,
                    step: Some(step),
                    step_finished: true,
                },
                ProgressEvent::StepProgress {
                    step,
                    current,
                    total,
                } => ExportProgressEvent {
                    run_id: forward_run_id.clone(),
                    message: Some(match total {
                        Some(total) => format!("{step}: {current}/{total}"),
                        None => format!("{step}: {current}"),
                    }),
                    step: None,
                    step_finished: false,
                },
            };
            // A closed window means nobody is listening; the export still finishes and
            // still records its history row, which is what a user who closed the window
            // mid-run would expect to find next time.
            let _ = forward_app.emit(PROGRESS_EVENT, payload);
        }
    });

    std::thread::spawn(move || {
        let outcome = open_database().and_then(|mut connection| {
            run_to_completion(
                &mut connection,
                &root,
                &output_root,
                &config,
                &file_overrides,
                &sender,
                &cancel,
            )
        });
        // Dropping the sender ends the forwarding thread's loop.
        drop(sender);

        let saved = outcome
            .as_ref()
            .ok()
            .filter(|report| report.successful && !report.cancelled)
            .and_then(|report| report.result_path.clone());

        let finished = match outcome {
            Ok(report) => ExportFinishedEvent {
                run_id: thread_run_id.clone(),
                report: Some(report),
                error: None,
                error_code: None,
            },
            Err(error) => ExportFinishedEvent {
                run_id: thread_run_id.clone(),
                report: None,
                error: Some(error.message),
                error_code: error.code,
            },
        };

        // Deregistered before the event is emitted, so a cancel arriving in response to
        // the finish notification cannot reach a token nobody owns any more.
        runs.finish(&thread_run_id);
        let _ = app.emit(FINISHED_EVENT, finished);

        if let Some(path) = saved {
            super::reveal::after_save(std::path::Path::new(&path), &config);
        }
    });

    Ok(run_id)
}

/// The export itself, on the background thread.
///
/// Takes the database connection as a parameter rather than opening it: that is what
/// lets the tests drive a whole export against a temporary database instead of the
/// user's real history file, and an export is far too consequential to have its only
/// coverage be a mocked one.
///
/// `pub` rather than `pub(crate)` so the integration tests in `tests/` can reach it —
/// that is the whole reason this crate has a `[lib]` target alongside its binary.
pub fn run_to_completion(
    connection: &mut homedeck_storage::Connection,
    root: &std::path::Path,
    output_root: &std::path::Path,
    config: &Config,
    file_overrides: &HashMap<String, bool>,
    sender: &homedeck_core::ProgressSender,
    cancel: &homedeck_core::CancellationToken,
) -> CommandResult<ExportReport> {
    let outcome = homedeck_engine::run_export(
        connection,
        root,
        output_root,
        config,
        file_overrides,
        sender,
        cancel,
    )?;

    let critical_findings = outcome
        .analytics
        .as_ref()
        .map(|analytics| {
            analytics
                .scan_result
                .findings
                .iter()
                .filter(|finding| finding.severity == "critical")
                .count()
        })
        .unwrap_or(0);

    Ok(ExportReport {
        run_id: outcome.run_id,
        project: homedeck_core::display_path(root),
        profile: config.normalized_export_profile().to_string(),
        safe_mode: config.normalized_safe_export_mode().to_string(),
        diff_mode: config.normalized_diff_export_mode().to_string(),
        successful: outcome.successful,
        cancelled: outcome.cancelled,
        files_copied: outcome.copy_stats.files_copied,
        files_skipped: outcome.copy_stats.files_skipped,
        errors: outcome.copy_stats.errors,
        result_path: outcome
            .archive_result
            .primary_result()
            .map(homedeck_core::display_path),
        archives: outcome
            .archive_result
            .archives
            .iter()
            .map(|path| homedeck_core::display_path(path))
            .collect(),
        staging_dir: homedeck_core::display_path(&outcome.paths.staging_dir),
        critical_findings,
    })
}

/// Asks a running export to stop.
///
/// Returns `Ok` for an unknown id: the run may have finished between the user pressing
/// the button and this arriving, and surfacing that race as an error would be noise.
/// The pipeline's own guarantees take it from here — steps 7 and 8 still run, the
/// history row is still written, and staging is still cleaned up.
#[tauri::command]
pub fn cancel_export(state: State<'_, AppState>, run_id: String) -> CommandResult<()> {
    state.runs.cancel(&run_id);
    Ok(())
}
