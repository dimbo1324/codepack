//! Which files the document holds. The export plan decides, exactly as it does for the
//! archive export; the scope and the per-file choices narrow it.

use homedeck_core::CancellationToken;
use homedeck_diff::DiffSelection;
use homedeck_scanner::{ExportPlan, PlannedFile};
use homedeck_security::should_skip_file_for_safety;

use crate::error::{EngineError, Result, is_cancellation_error};
use crate::plan::{combined_selected_paths, plan_export};
use crate::relpath::to_relative_path;

use super::options::{SingleFileJob, SingleFileScope};

const NO_BASELINE_WARNING: &str =
    "no earlier successful export of this project is recorded, so every file is included";
const NO_GIT_WARNING: &str =
    "Git changes could not be read for this project, so every file is included";
const EMPTY_SCOPE_WARNING: &str = "no file matches the chosen scope";

pub(super) struct Selection {
    /// In output order: by path ignoring case, then exactly.
    pub(super) files: Vec<PlannedFile>,
    pub(super) excluded_by_plan: usize,
    pub(super) excluded_by_scope: usize,
    /// The normalised mode, which decides redaction.
    pub(super) safety_mode: String,
    pub(super) warnings: Vec<String>,
}

pub(super) fn select(job: &SingleFileJob<'_>, cancel: &CancellationToken) -> Result<Selection> {
    let options = job.options;
    let mut plan_config = job.config.clone();
    plan_config.safe_export_mode = options.safety_mode.clone();
    plan_config.diff_export_mode = options.scope.as_str().to_string();
    let safety_mode = plan_config.normalized_safe_export_mode().to_string();
    let baseline = match options.scope {
        SingleFileScope::LastExport => job.previous_snapshot,
        SingleFileScope::All | SingleFileScope::Uncommitted => None,
    };

    let outcome = plan_export(
        job.source_root,
        &plan_config,
        &options.file_overrides,
        baseline,
        cancel,
    )
    .map_err(|error| {
        if is_cancellation_error(&error) {
            EngineError::Cancelled
        } else {
            error
        }
    })?;
    let mut warnings = overrides_the_safety_mode_refuses(job, &outcome.export_plan, &safety_mode);

    let include = match options.scope {
        SingleFileScope::All => None,
        SingleFileScope::LastExport if baseline.is_none() => {
            warnings.push(NO_BASELINE_WARNING.to_string());
            None
        }
        SingleFileScope::LastExport => outcome.include_relative_paths,
        SingleFileScope::Uncommitted => {
            if !outcome.diff_selection.is_limited() {
                warnings.push(NO_GIT_WARNING.to_string());
            }
            within_project(job, outcome.diff_selection)
        }
    };

    let excluded_by_plan = outcome.export_plan.excluded_files.len();
    let mut files = outcome.export_plan.included_files;
    let planned = files.len();
    if let Some(include) = &include {
        files.retain(|file| include.contains(&file.relative_path));
        if files.is_empty() {
            warnings.push(EMPTY_SCOPE_WARNING.to_string());
        }
    }
    files.sort_by_cached_key(|file| {
        (
            file.relative_path.to_lowercase(),
            file.relative_path.clone(),
        )
    });
    Ok(Selection {
        excluded_by_scope: planned - files.len(),
        files,
        excluded_by_plan,
        safety_mode,
        warnings,
    })
}

/// The uncommitted paths as the project names them, with the per-file choices applied.
fn within_project(
    job: &SingleFileJob<'_>,
    selection: DiffSelection,
) -> Option<std::collections::HashSet<String>> {
    let selection = homedeck_diff::scope_to_directory(selection, job.source_root);
    combined_selected_paths(&selection, &job.options.file_overrides)
}

/// A requested file the safety mode keeps out must not disappear silently.
fn overrides_the_safety_mode_refuses(
    job: &SingleFileJob<'_>,
    plan: &ExportPlan,
    safety_mode: &str,
) -> Vec<String> {
    let comparable = |path: &str| path.replace('\\', "/").to_lowercase();
    let mut requested: Vec<String> = job
        .options
        .file_overrides
        .iter()
        .filter(|(_, include)| **include)
        .map(|(path, _)| comparable(path))
        .collect();
    requested.sort_unstable();
    if requested.is_empty() {
        return Vec::new();
    }
    plan.excluded_files
        .iter()
        .filter(|file| {
            requested
                .binary_search(&comparable(&file.relative_path))
                .is_ok()
        })
        .filter_map(|file| {
            let decision =
                should_skip_file_for_safety(&to_relative_path(&file.relative_path), safety_mode);
            decision.skip.then(|| {
                format!(
                    "{} stays excluded by the {safety_mode} safety mode: {}",
                    file.relative_path.replace('\\', "/"),
                    decision.reason
                )
            })
        })
        .collect()
}
