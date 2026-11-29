//! Questions about past exports that need both the history database and the snapshot
//! types: the baseline of a project, and what changed between two runs. Read-only.

use std::collections::BTreeMap;
use std::path::Path;

use codepack_diff::Snapshot;
use codepack_storage::{
    Connection, ExportRunRecord, StoredSnapshotFile, find_export_run, find_project_ids,
    latest_snapshot, list_export_runs, snapshot_for_run,
};
use serde::Serialize;

use crate::error::{EngineError, Result};
use crate::storage::stored_snapshot_to_diff_snapshot;

/// The snapshot of `source_root`'s latest successful export, or `None` when it has
/// never had one. The project is found under every spelling of its path that either front
/// end has ever recorded ([`codepack_core::history_key_spellings`]), so a run made by the
/// CLI is the baseline of the desktop and the other way round.
pub fn load_last_snapshot(conn: &Connection, source_root: &Path) -> Result<Option<Snapshot>> {
    for project_id in project_ids_for_root(conn, source_root)? {
        if let Some((_, files)) = latest_snapshot(conn, project_id)? {
            return Ok(Some(stored_snapshot_to_diff_snapshot(files)));
        }
    }
    Ok(None)
}

/// The `project` rows of `source_root` under any spelling of its path, the history key's
/// row first. Empty when the project has never been exported.
pub fn project_ids_for_root(conn: &Connection, source_root: &Path) -> Result<Vec<i64>> {
    Ok(find_project_ids(
        conn,
        &codepack_core::history_key_spellings(source_root),
    )?)
}

/// The newest `limit` runs of `source_root` across every spelling it was recorded under,
/// newest first. Empty for a project that has never been exported; creates no row.
pub fn list_runs_for_root(
    conn: &Connection,
    source_root: &Path,
    limit: usize,
) -> Result<Vec<ExportRunRecord>> {
    let mut runs = Vec::new();
    for project_id in project_ids_for_root(conn, source_root)? {
        runs.extend(list_export_runs(conn, Some(project_id), limit)?);
    }
    runs.sort_by_key(|run| std::cmp::Reverse((run.started_at, run.id)));
    runs.truncate(limit);
    Ok(runs)
}

/// A file present in only one of the two runs. `path` is `/`-separated and relative to
/// the project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComparedFile {
    pub path: String,
    pub size_bytes: u64,
}

/// A file whose content differs between the runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModifiedFile {
    pub path: String,
    pub old_size_bytes: u64,
    pub new_size_bytes: u64,
}

/// What changed in a project from the base run to the target run. Every list is ordered
/// by path, ignoring case first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunComparison {
    pub base_run_id: i64,
    pub target_run_id: i64,
    pub added: Vec<ComparedFile>,
    pub removed: Vec<ComparedFile>,
    pub modified: Vec<ModifiedFile>,
    pub unchanged_count: usize,
}

/// Compares the snapshots two runs of one project recorded. Content is compared by
/// hash, so a file rewritten with the same bytes counts as unchanged.
pub fn compare_export_runs(
    conn: &Connection,
    base_run_id: i64,
    target_run_id: i64,
) -> Result<RunComparison> {
    let base_run = require_run(conn, base_run_id)?;
    let target_run = require_run(conn, target_run_id)?;
    if base_run.project_id != target_run.project_id {
        return Err(EngineError::RunsFromDifferentProjects {
            base_run_id,
            target_run_id,
        });
    }
    let base = files_of(conn, base_run_id)?;
    let mut target = files_of(conn, target_run_id)?;

    let mut comparison = RunComparison {
        base_run_id,
        target_run_id,
        added: Vec::new(),
        removed: Vec::new(),
        modified: Vec::new(),
        unchanged_count: 0,
    };
    for (key, old) in base {
        match target.remove(&key) {
            None => comparison.removed.push(compared(key.1, &old)),
            Some(new) if new.sha256 != old.sha256 => comparison.modified.push(ModifiedFile {
                path: key.1,
                old_size_bytes: bytes_of(&old),
                new_size_bytes: bytes_of(&new),
            }),
            Some(_) => comparison.unchanged_count += 1,
        }
    }
    comparison.added = target
        .into_iter()
        .map(|(key, file)| compared(key.1, &file))
        .collect();
    Ok(comparison)
}

fn require_run(conn: &Connection, run_id: i64) -> Result<ExportRunRecord> {
    find_export_run(conn, run_id)?.ok_or(EngineError::RunNotFound { run_id })
}

/// One run's files keyed by `(lowercased path, path)`, which is the output order.
fn files_of(
    conn: &Connection,
    run_id: i64,
) -> Result<BTreeMap<(String, String), StoredSnapshotFile>> {
    let (_, files) =
        snapshot_for_run(conn, run_id)?.ok_or(EngineError::RunWithoutSnapshot { run_id })?;
    Ok(files
        .into_iter()
        .map(|file| {
            // Snapshots store the legacy backslash spelling.
            let path = file.rel_path.replace('\\', "/");
            ((path.to_lowercase(), path), file)
        })
        .collect())
}

fn compared(path: String, file: &StoredSnapshotFile) -> ComparedFile {
    ComparedFile {
        path,
        size_bytes: bytes_of(file),
    }
}

fn bytes_of(file: &StoredSnapshotFile) -> u64 {
    u64::try_from(file.size_bytes).unwrap_or(0)
}

#[cfg(test)]
mod tests;
