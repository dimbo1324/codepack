//! Writing a whole project's readable source into one Markdown or TXT file, and
//! cancelling that.
//!
//! Mirrors `commands::export`: [`start_single_file_export`] validates its inputs, mints
//! a run id, registers the cancellation token in [`AppState::runs`], and returns while
//! the work continues on a background thread. Progress arrives as `onefile:progress`
//! and the outcome as exactly one `onefile:finished`.
//!
//! What goes into the file, and how it is redacted, is decided by
//! `codepack_engine::single_file`; this module only adapts it to the webview.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use codepack_core::config::Config;
use codepack_core::{CancellationToken, LogEvent, LogLevel, ProgressEvent};
use codepack_engine::EngineError;
use codepack_engine::single_file::{
    PathStyle, SingleFileFormat, SingleFileJob, SingleFileOptions, default_file_name,
    export_single_file,
};
use tauri::{AppHandle, Emitter, State};

use crate::dto::{SingleFileFinishedEvent, SingleFileProgressEvent};
use crate::error::{CommandError, CommandResult};
use crate::state::AppState;

use super::resolve_project_root;

#[cfg(test)]
mod tests;

pub const PROGRESS_EVENT: &str = "onefile:progress";
pub const FINISHED_EVENT: &str = "onefile:finished";

/// A progress event is sent at most this often...
pub const PROGRESS_MIN_INTERVAL: Duration = Duration::from_millis(100);
/// ...or after this many files since the last one, whichever comes first. The final
/// `done == total` event is always sent.
pub const PROGRESS_FILE_STRIDE: usize = 50;

/// The file name the save dialog is pre-filled with: `<project>-source.<md|txt>`.
#[tauri::command]
pub fn default_single_file_name(project_root: String, format: String) -> String {
    let raw = PathBuf::from(&project_root);
    let root = raw.canonicalize().unwrap_or(raw);
    default_file_name(&root, SingleFileFormat::from_value(&format))
}

/// Starts a single-file export and returns its run id.
///
/// `format` is `md` or `txt`, `path_style` is `relative` or `absolute`, `safety_mode`
/// is `full`, `balanced` or `safe`; unknown values take the engine's defaults.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn start_single_file_export(
    app: AppHandle,
    state: State<'_, AppState>,
    project_root: String,
    output_path: String,
    config: Config,
    format: String,
    path_style: String,
    safety_mode: String,
) -> CommandResult<String> {
    let root = resolve_project_root(&project_root)?;
    let output = validate_output_path(&root, &output_path)?;
    let options = SingleFileOptions {
        format: SingleFileFormat::from_value(&format),
        path_style: PathStyle::from_value(&path_style),
        safety_mode,
        ..SingleFileOptions::default()
    };

    let (run_id, cancel) = state.runs.start();
    let runs = state.runs.clone();
    let thread_run_id = run_id.clone();
    let log_sink = super::open_log_sink(&config);

    std::thread::spawn(move || {
        let progress_app = app.clone();
        let finished = run_single_file(
            &thread_run_id,
            &root,
            &output,
            &config,
            &options,
            &|event| {
                let _ = progress_app.emit(PROGRESS_EVENT, event);
            },
            &cancel,
        );
        if let Some(sink) = &log_sink {
            sink.record(&thread_run_id, &outcome_log_event(&finished));
        }

        runs.finish(&thread_run_id);
        let _ = app.emit(FINISHED_EVENT, finished);
    });

    Ok(run_id)
}

/// Asks a running single-file export to stop. An unknown id is not an error — see
/// `export::cancel_export` for the identical race.
#[tauri::command]
pub fn cancel_single_file_export(state: State<'_, AppState>, run_id: String) -> CommandResult<()> {
    state.runs.cancel(&run_id);
    Ok(())
}

/// Checks the destination before the run is started, so an obviously wrong one is
/// refused by the call itself rather than by a later `onefile:finished` error.
///
/// The file's folder does not have to exist yet — the engine creates it — but the
/// nearest existing ancestor must be a folder, and the destination must not lie inside
/// the project (invariant I2; the engine checks again before writing).
pub fn validate_output_path(root: &Path, output_path: &str) -> CommandResult<PathBuf> {
    let trimmed = output_path.trim();
    if trimmed.is_empty() {
        return Err(CommandError::new("no output file was given"));
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err(CommandError::new(format!(
            "the output file must be an absolute path: {trimmed}"
        )));
    }
    if path.is_dir() {
        return Err(CommandError::new(format!(
            "{} is a folder; choose a file name to save into",
            path.display()
        )));
    }
    let Some(parent) = path.parent().filter(|_| path.file_name().is_some()) else {
        return Err(CommandError::new(format!(
            "{} does not name a file",
            path.display()
        )));
    };
    let mut ancestor = parent;
    while !ancestor.exists() {
        match ancestor.parent() {
            Some(next) => ancestor = next,
            None => break,
        }
    }
    if !ancestor.is_dir() {
        return Err(CommandError::new(format!(
            "cannot create the folder for {}: {} is not a folder",
            path.display(),
            ancestor.display()
        )));
    }

    match codepack_core::validate_destination_outside(root, &path) {
        Ok(_) => Ok(path),
        Err(codepack_core::DestinationError::Inside {
            source_root,
            destination,
        }) => Err(CommandError::new(format!(
            "refusing to write {}: it is inside {}, the project being exported, and an \
             export never writes into the source folder",
            destination.display(),
            source_root.display()
        ))),
        Err(error) => Err(CommandError::new(error)),
    }
}

/// The export itself, on the background thread, reduced to the `onefile:finished`
/// payload. Never fails: every outcome, including cancellation, is a payload.
///
/// `pub` and free of any `AppHandle` so tests drive a real run and inspect exactly the
/// events the webview would receive.
pub fn run_single_file(
    run_id: &str,
    root: &Path,
    output: &Path,
    config: &Config,
    options: &SingleFileOptions,
    emit_progress: &dyn Fn(SingleFileProgressEvent),
    cancel: &CancellationToken,
) -> SingleFileFinishedEvent {
    let throttle = ProgressThrottle::default();
    let on_progress = |done: usize, total: usize| {
        if throttle.should_emit(done, total, Instant::now()) {
            emit_progress(SingleFileProgressEvent {
                run_id: run_id.to_string(),
                done,
                total,
            });
        }
    };

    let mut finished = SingleFileFinishedEvent {
        run_id: run_id.to_string(),
        ok: false,
        cancelled: false,
        error: None,
        output_path: None,
        files_written: 0,
        skipped_binary: 0,
        skipped_too_large: 0,
        skipped_unreadable: 0,
        excluded_by_plan: 0,
        redacted_substitutions: 0,
        output_bytes: 0,
    };
    let job = SingleFileJob {
        source_root: root,
        config,
        options,
        // The command offers no scope yet, so no baseline is needed.
        previous_snapshot: None,
    };
    match export_single_file(&job, output, &on_progress, cancel) {
        Ok(outcome) => {
            finished.ok = true;
            finished.output_path = Some(outcome.output_path.display().to_string());
            finished.files_written = outcome.files_written;
            finished.skipped_binary = outcome.skipped_binary;
            finished.skipped_too_large = outcome.skipped_too_large;
            finished.skipped_unreadable = outcome.skipped_unreadable;
            finished.excluded_by_plan = outcome.excluded_by_plan;
            finished.redacted_substitutions = outcome.redacted_substitutions;
            finished.output_bytes = outcome.output_bytes;
        }
        Err(error) if matches!(error, EngineError::Cancelled) || cancel.is_cancelled() => {
            finished.cancelled = true;
        }
        Err(error) => finished.error = Some(CommandError::from(error).message),
    }
    finished
}

/// Decides which `on_progress` calls become events. `Cell`s because the engine takes
/// its callback as `&dyn Fn`.
#[derive(Default)]
struct ProgressThrottle {
    last: Cell<Option<(Instant, usize)>>,
}

impl ProgressThrottle {
    fn should_emit(&self, done: usize, total: usize, now: Instant) -> bool {
        let due = match self.last.get() {
            None => true,
            Some((at, last_done)) => {
                done >= total
                    || done.saturating_sub(last_done) >= PROGRESS_FILE_STRIDE
                    || now.saturating_duration_since(at) >= PROGRESS_MIN_INTERVAL
            }
        };
        if due {
            self.last.set(Some((now, done)));
        }
        due
    }
}

/// One activity-log line per run, so a failure is diagnosable after the window closed.
/// The error text is already redacted by [`CommandError`].
fn outcome_log_event(finished: &SingleFileFinishedEvent) -> ProgressEvent {
    let (level, message) = if finished.ok {
        (
            LogLevel::Info,
            format!(
                "single-file export finished: {} files written, {} bytes",
                finished.files_written, finished.output_bytes
            ),
        )
    } else if finished.cancelled {
        (
            LogLevel::Warn,
            "single-file export cancelled; no file was written".to_string(),
        )
    } else {
        (
            LogLevel::Error,
            format!(
                "single-file export failed: {}",
                finished.error.as_deref().unwrap_or("unknown error")
            ),
        )
    };
    ProgressEvent::Log(LogEvent { level, message })
}
