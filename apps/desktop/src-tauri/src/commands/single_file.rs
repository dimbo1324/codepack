//! A whole project's readable source as one Markdown or TXT document: planning it,
//! writing it to a file, putting it on the clipboard, and cancelling the write.
//!
//! The write mirrors `commands::export`: [`start_single_file_export`] validates its
//! inputs, mints a run id, registers the cancellation token in [`AppState::runs`], and
//! returns while the work continues on a background thread. Progress arrives as
//! `onefile:progress` and the outcome as exactly one `onefile:finished`. Planning and
//! copying answer the call itself, from the blocking pool.
//!
//! What goes into the document, and how it is redacted, is decided by
//! `homedeck_engine::single_file`; this module only adapts it to the webview, with the
//! one addition [`copy_with`] documents.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use homedeck_core::config::Config;
use homedeck_core::{CancellationToken, LogEvent, LogLevel, ProgressEvent};
use homedeck_engine::single_file::{
    self as engine, CLIPBOARD_MAX_BYTES, SingleFileFormat, SingleFileJob, SingleFileOptions,
    SingleFileScope, default_file_name,
};
use homedeck_engine::{EngineError, Snapshot};
use homedeck_storage::Connection;
use tauri::{AppHandle, Emitter, Runtime, State};

use crate::dto::{
    SingleFileClipboard, SingleFileFinishedEvent, SingleFilePlanReport, SingleFileProgressEvent,
};
use crate::error::{CommandError, CommandResult, code};
use crate::state::AppState;

use super::{blocking, open_database, resolve_project_root};

#[cfg(test)]
mod tests;

pub const PROGRESS_EVENT: &str = "onefile:progress";
pub const FINISHED_EVENT: &str = "onefile:finished";

/// A progress event is sent at most this often...
pub const PROGRESS_MIN_INTERVAL: Duration = Duration::from_millis(100);
/// ...or after this many files since the last one, whichever comes first. The final
/// `done == total` event is always sent.
pub const PROGRESS_FILE_STRIDE: usize = 50;

/// The safety mode whose file output is not redacted.
const UNREDACTED_MODE: &str = "full";

/// The file name the save dialog is pre-filled with: `<project>-source.<md|txt>`.
#[tauri::command]
pub fn default_single_file_name(project_root: String, format: String) -> String {
    let raw = PathBuf::from(&project_root);
    let root = raw.canonicalize().unwrap_or(raw);
    default_file_name(&root, SingleFileFormat::from_value(&format))
}

/// What [`start_single_file_export`] would write, without writing anything.
#[tauri::command]
pub async fn plan_single_file(
    state: State<'_, AppState>,
    project_root: String,
    config: Config,
    options: SingleFileOptions,
) -> CommandResult<SingleFilePlanReport> {
    let run = state.runs.scoped();
    blocking(move || {
        let root = resolve_project_root(&project_root)?;
        plan_with(&root, &config, &options, open_database, run.cancel_token())
    })
    .await
}

/// The document as text for the clipboard; refused when it is too large for one.
#[tauri::command]
pub async fn copy_single_file(
    state: State<'_, AppState>,
    project_root: String,
    config: Config,
    options: SingleFileOptions,
) -> CommandResult<SingleFileClipboard> {
    let run = state.runs.scoped();
    blocking(move || {
        let root = resolve_project_root(&project_root)?;
        copy_with(
            &root,
            &config,
            &options,
            open_database,
            CLIPBOARD_MAX_BYTES,
            run.cancel_token(),
        )
    })
    .await
}

/// Starts a single-file export and returns its run id.
#[tauri::command]
pub fn start_single_file_export<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    project_root: String,
    output_path: String,
    config: Config,
    options: SingleFileOptions,
) -> CommandResult<String> {
    let root = resolve_project_root(&project_root)?;
    let output = validate_output_path(&root, &output_path)?;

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
            open_database,
            &|event| {
                let _ = progress_app.emit(PROGRESS_EVENT, event);
            },
            &cancel,
        );
        if let Some(sink) = &log_sink {
            sink.record(&thread_run_id, &outcome_log_event(&finished));
        }

        runs.finish(&thread_run_id);
        let saved = finished.ok.then(|| finished.output_path.clone()).flatten();
        let _ = app.emit(FINISHED_EVENT, finished);

        if let Some(path) = saved {
            super::reveal::after_save(Path::new(&path), &config);
        }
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

/// The `last_export` scope's baseline. `history` is opened only for that scope.
///
/// `root` must be [`resolve_project_root`]'s spelling, which is the one the desktop's own
/// exports are recorded under.
fn previous_snapshot(
    root: &Path,
    scope: SingleFileScope,
    history: impl FnOnce() -> CommandResult<Connection>,
) -> CommandResult<Option<Snapshot>> {
    if scope != SingleFileScope::LastExport {
        return Ok(None);
    }
    Ok(homedeck_engine::load_last_snapshot(&history()?, root)?)
}

/// [`plan_single_file`] against a supplied history database.
pub fn plan_with(
    root: &Path,
    config: &Config,
    options: &SingleFileOptions,
    history: impl FnOnce() -> CommandResult<Connection>,
    cancel: &CancellationToken,
) -> CommandResult<SingleFilePlanReport> {
    let previous = previous_snapshot(root, options.scope, history)?;
    let job = SingleFileJob {
        source_root: root,
        config,
        options,
        previous_snapshot: previous.as_ref(),
    };
    let plan = engine::plan_single_file(&job, cancel)?;
    Ok(SingleFilePlanReport {
        files: plan.files,
        total_bytes: plan.total_bytes,
        estimated_tokens: plan.estimated_tokens,
        parts: plan.parts,
        skipped_binary: plan.skipped_binary,
        skipped_too_large: plan.skipped_too_large,
        skipped_unreadable: plan.skipped_unreadable,
        // One "left out" figure: the front end shows no separate one for the scope.
        excluded_by_plan: plan.excluded_by_plan + plan.excluded_by_scope,
        warnings: plan.warnings,
    })
}

/// [`copy_single_file`] against a supplied history database and size limit.
///
/// Redacted even in the `full` mode, whose file output is not: a secret's value never
/// reaches the clipboard in the clear (invariant I3). The mode still decides which files
/// are copied.
pub fn copy_with(
    root: &Path,
    config: &Config,
    options: &SingleFileOptions,
    history: impl FnOnce() -> CommandResult<Connection>,
    max_bytes: u64,
    cancel: &CancellationToken,
) -> CommandResult<SingleFileClipboard> {
    let previous = previous_snapshot(root, options.scope, history)?;
    let job = SingleFileJob {
        source_root: root,
        config,
        options,
        previous_snapshot: previous.as_ref(),
    };
    let rendered = engine::render_single_file_to_string(&job, max_bytes, cancel)?;

    if homedeck_security::normalise_mode(&options.safety_mode) != UNREDACTED_MODE {
        return Ok(SingleFileClipboard {
            text: rendered.text,
            bytes: rendered.bytes,
            estimated_tokens: rendered.estimated_tokens,
        });
    }
    let text =
        homedeck_security::Redactor::new(config.redaction_labels).redact_secrets(&rendered.text);
    let bytes = text.len() as u64;
    Ok(SingleFileClipboard {
        estimated_tokens: homedeck_tokens::estimate_tokens_fallback(bytes),
        bytes,
        text,
    })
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
        return Err(CommandError::coded(
            code::NO_OUTPUT_FILE,
            "no output file was given",
        ));
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err(CommandError::coded(
            code::OUTPUT_NOT_ABSOLUTE,
            format!("the output file must be an absolute path: {trimmed}"),
        ));
    }
    if path.is_dir() {
        return Err(CommandError::coded(
            code::OUTPUT_IS_FOLDER,
            format!(
                "{} is a folder; choose a file name to save into",
                homedeck_core::display_path(&path)
            ),
        ));
    }
    let Some(parent) = path.parent().filter(|_| path.file_name().is_some()) else {
        return Err(CommandError::coded(
            code::OUTPUT_NOT_A_FILE,
            format!("{} does not name a file", path.display()),
        ));
    };
    let mut ancestor = parent;
    while !ancestor.exists() {
        match ancestor.parent() {
            Some(next) => ancestor = next,
            None => break,
        }
    }
    if !ancestor.is_dir() {
        return Err(CommandError::coded(
            code::OUTPUT_PARENT_NOT_A_FOLDER,
            format!(
                "cannot create the folder for {}: {} is not a folder",
                path.display(),
                ancestor.display()
            ),
        ));
    }

    match homedeck_core::validate_destination_outside(root, &path) {
        Ok(_) => Ok(path),
        Err(homedeck_core::DestinationError::Inside {
            source_root,
            destination,
        }) => Err(CommandError::coded(
            code::INSIDE_SOURCE,
            format!(
                "refusing to write {}: it is inside {}, the project being exported, and an \
                 export never writes into the source folder",
                destination.display(),
                source_root.display()
            ),
        )),
        Err(error) => Err(CommandError::new(error)),
    }
}

/// The export itself, on the background thread, reduced to the `onefile:finished`
/// payload. Never fails: every outcome, including cancellation, is a payload.
///
/// `pub` and free of any `AppHandle` so tests drive a real run and inspect exactly the
/// events the webview would receive.
#[allow(clippy::too_many_arguments)]
pub fn run_single_file(
    run_id: &str,
    root: &Path,
    output: &Path,
    config: &Config,
    options: &SingleFileOptions,
    history: impl FnOnce() -> CommandResult<Connection>,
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
        error_code: None,
        output_path: None,
        output_paths: Vec::new(),
        files_written: 0,
        skipped_binary: 0,
        skipped_too_large: 0,
        skipped_unreadable: 0,
        excluded_by_plan: 0,
        redacted_substitutions: 0,
        output_bytes: 0,
        estimated_tokens: 0,
    };
    let previous = match previous_snapshot(root, options.scope, history) {
        Ok(previous) => previous,
        Err(error) => {
            finished.error = Some(error.message);
            finished.error_code = error.code;
            return finished;
        }
    };
    let job = SingleFileJob {
        source_root: root,
        config,
        options,
        previous_snapshot: previous.as_ref(),
    };
    match engine::export_single_file(&job, output, &on_progress, cancel) {
        Ok(outcome) => {
            finished.ok = true;
            finished.output_path = Some(outcome.output_path.display().to_string());
            finished.output_paths = outcome
                .output_paths
                .iter()
                .map(|path| path.display().to_string())
                .collect();
            finished.files_written = outcome.files_written;
            finished.skipped_binary = outcome.skipped_binary;
            finished.skipped_too_large = outcome.skipped_too_large;
            finished.skipped_unreadable = outcome.skipped_unreadable;
            finished.excluded_by_plan = outcome.excluded_by_plan + outcome.excluded_by_scope;
            finished.redacted_substitutions = outcome.redacted_substitutions;
            finished.output_bytes = outcome.output_bytes;
            finished.estimated_tokens = outcome.estimated_tokens;
        }
        Err(error) if matches!(error, EngineError::Cancelled) || cancel.is_cancelled() => {
            finished.cancelled = true;
        }
        Err(error) => {
            let error = CommandError::from(error);
            finished.error = Some(error.message);
            finished.error_code = error.code;
        }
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
