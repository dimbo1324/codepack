//! Questions about past exports that need both the history database and the snapshot
//! types: the baseline of a project, and what changed between two runs. Read-only.

use std::collections::BTreeMap;
use std::path::Path;

use codepack_diff::Snapshot;
use codepack_storage::{
    Connection, ExportRunRecord, StoredSnapshotFile, find_export_run, find_project_id,
    latest_snapshot, snapshot_for_run,
};
use serde::Serialize;

use crate::error::{EngineError, Result};
use crate::storage::stored_snapshot_to_diff_snapshot;

/// The snapshot of `source_root`'s latest successful export, or `None` when it has
/// never had one. `source_root` must be spelled as it was given to
/// [`crate::run_export`], which records projects under that spelling.
pub fn load_last_snapshot(conn: &Connection, source_root: &Path) -> Result<Option<Snapshot>> {
    let Some(project_id) = find_project_id(conn, &source_root.display().to_string())? else {
        return Ok(None);
    };
    Ok(
        latest_snapshot(conn, project_id)?
            .map(|(_, files)| stored_snapshot_to_diff_snapshot(files)),
    )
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
