//! Past export runs, read from the history database, and what changed between two of
//! them.

use codepack_core::time::UtcDateTime;
use codepack_engine::RunComparison;
use codepack_storage::Connection;

use crate::dto::{HistoryEntry, HistoryReport};
use crate::error::CommandResult;

use super::{open_database, resolve_project_root};

#[cfg(test)]
mod tests;

/// How many runs to return when the caller does not say. Matches the default retention
/// window, so "show me everything" and "show me the default page" agree.
const DEFAULT_LIMIT: usize = 50;
const MAX_LIMIT: usize = 1000;

/// Lists past runs, newest first.
///
/// `project_root` narrows to one project; `None` returns runs across all of them, which
/// is what the History page shows before a project is opened.
///
/// An unknown project is not an error: a project with no runs yet and a project that was
/// never opened look the same from here, and both should render as an empty list rather
/// than a failure.
#[tauri::command(async)]
pub fn fetch_history(
    project_root: Option<String>,
    limit: Option<usize>,
) -> CommandResult<HistoryReport> {
    fetch_history_from(&open_database()?, project_root.as_deref(), limit)
}

/// [`fetch_history`] against a supplied history database.
pub fn fetch_history_from(
    connection: &Connection,
    project_root: Option<&str>,
    limit: Option<usize>,
) -> CommandResult<HistoryReport> {
    let limit = limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);

    let (project_id, project) = match project_root {
        Some(path) if !path.is_empty() => {
            let root = resolve_project_root(path)?;
            let root_text = root.display().to_string();
            let id = codepack_storage::find_project_id(connection, &root_text)?;
            (id, Some(root_text))
        }
        _ => (None, None),
    };

    // A project that exists but has no runs, and a project that was never recorded, both
    // yield an empty list. Querying with `Some(id)` for the first and short-circuiting
    // for the second keeps the two indistinguishable to the caller, which is correct:
    // the answer to "what has this project exported?" is "nothing" either way.
    let runs = if project.is_some() && project_id.is_none() {
        Vec::new()
    } else {
        codepack_storage::list_export_runs(connection, project_id, limit)?
            .into_iter()
            .map(|record| HistoryEntry {
                id: record.id,
                project_name: record.project_name,
                project_root: record.project_root,
                started_at: record.started_at,
                started_at_utc: UtcDateTime::from_unix_seconds(record.started_at)
                    .format_human_utc(),
                // A run is successful when it produced a snapshot baseline — the same
                // gate `record_export_run` uses, so this cannot disagree with what the
                // database actually did (invariant I6).
                successful: record.produced_snapshot,
                cancelled: record.cancelled,
                produced_snapshot: record.produced_snapshot,
                profile: record.profile,
                safe_mode: record.safe_mode,
                diff_mode: record.diff_mode,
                files_copied: record.files_copied,
                bytes_total: record.bytes_total,
                tokens_est: record.tokens_est,
                redacted_count: record.redacted_count,
                result_path: record.result_path,
            })
            .collect()
    };

    Ok(HistoryReport { project, runs })
}

/// What changed in a project between two of its runs. Both must have recorded a
/// snapshot, which the engine checks.
#[tauri::command(async)]
pub fn compare_export_runs(base_run_id: i64, target_run_id: i64) -> CommandResult<RunComparison> {
    compare_export_runs_from(&open_database()?, base_run_id, target_run_id)
}

/// [`compare_export_runs`] against a supplied history database.
pub fn compare_export_runs_from(
    connection: &Connection,
    base_run_id: i64,
    target_run_id: i64,
) -> CommandResult<RunComparison> {
    Ok(codepack_engine::compare_export_runs(
        connection,
        base_run_id,
        target_run_id,
    )?)
}
