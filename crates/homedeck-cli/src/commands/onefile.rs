//! `homedeck onefile` — the whole project's readable source in one Markdown or text
//! file, or in several parts. The work is `homedeck_engine::single_file`; this module
//! resolves arguments and renders the result.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use homedeck_core::CancellationToken;
use homedeck_engine::Snapshot;
use homedeck_engine::single_file::{
    PathStyle, SingleFileFormat, SingleFileJob, SingleFileOptions, SingleFileOutcome,
    SingleFilePlan, SingleFileScope, default_file_name, export_single_file, plan_single_file,
};
use serde::Serialize;

use crate::cli::{ChangedScope, DiffMode, OnefileArgs, OnefileFormat, OnefilePaths};
use crate::commands::{self, ProjectContext};
use crate::error::{CliError, Result};
use crate::exit::Outcome;
use crate::output::{self, Format};

const GIT_REF_WARNING: &str = "the configured git_ref diff mode does not apply to onefile, so \
                               every file is included";

/// What every report says about the request.
#[derive(Debug, Serialize)]
struct Request {
    /// The file asked for. With several parts, the names are derived from it.
    output: String,
    format: &'static str,
    safety_mode: String,
    scope: &'static str,
    dry_run: bool,
}

#[derive(Debug, Serialize)]
struct OnefileReport {
    #[serde(flatten)]
    request: Request,
    /// Every file written, in part order.
    outputs: Vec<String>,
    parts: usize,
    files_written: usize,
    skipped_binary: usize,
    skipped_too_large: usize,
    skipped_unreadable: usize,
    excluded_by_plan: usize,
    excluded_by_scope: usize,
    redacted_substitutions: u32,
    bytes: u64,
    estimated_tokens: u64,
    warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
struct DryRunReport {
    #[serde(flatten)]
    request: Request,
    #[serde(flatten)]
    plan: SingleFilePlan,
}

pub(crate) fn run(args: &OnefileArgs, format: Format) -> Result<Outcome> {
    let context = commands::prepare(&args.project)?;
    let single_format = match args.format {
        OnefileFormat::Md => SingleFileFormat::Markdown,
        OnefileFormat::Txt => SingleFileFormat::Text,
    };
    let (scope, scope_warning) = resolve_scope(args, &context)?;
    let options = SingleFileOptions {
        format: single_format,
        path_style: match args.paths {
            OnefilePaths::Relative => PathStyle::Relative,
            OnefilePaths::Absolute => PathStyle::Absolute,
        },
        safety_mode: context.config.normalized_safe_export_mode().to_string(),
        include_tree: args.tree,
        split_max_tokens: args.split_tokens,
        scope,
        file_overrides: file_overrides(&context.root, &args.include, &args.exclude)?,
    };
    let previous_snapshot = baseline(&context.root, scope)?;
    let job = SingleFileJob {
        source_root: &context.root,
        config: &context.config,
        options: &options,
        previous_snapshot: previous_snapshot.as_ref(),
    };
    let output_path = args.out.clone().unwrap_or_else(|| {
        homedeck_core::desktop_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(default_file_name(&context.root, single_format))
    });
    let request = Request {
        output: output_path.display().to_string(),
        format: single_format.extension(),
        safety_mode: options.safety_mode.clone(),
        scope: scope.as_str(),
        dry_run: args.dry_run,
    };
    let cancel = CancellationToken::new();

    if args.dry_run {
        let mut plan = plan_single_file(&job, &cancel)?;
        plan.warnings.extend(scope_warning);
        let unreadable = plan.skipped_unreadable;
        let report = DryRunReport { request, plan };
        if format.is_json() {
            output::emit_json("onefile", &report)?;
        } else {
            print_plan(&report);
        }
        return Ok(outcome_for(unreadable));
    }

    let mut outcome = export_single_file(&job, &output_path, &|_, _| {}, &cancel)?;
    outcome.warnings.extend(scope_warning);
    let unreadable = outcome.skipped_unreadable;
    let report = written_report(request, outcome);
    if format.is_json() {
        output::emit_json("onefile", &report)?;
    } else {
        print_written(&report);
    }
    Ok(outcome_for(unreadable))
}

fn outcome_for(unreadable: usize) -> Outcome {
    if unreadable > 0 {
        Outcome::Incomplete
    } else {
        Outcome::Success
    }
}

/// `--changed` decides; without it the resolved diff mode does, so a project's
/// `.homedeck.toml` or `--diff` means here what it means to `export`. A git ref is the
/// one mode this command cannot apply: typed, it is refused; configured, it is said.
fn resolve_scope(
    args: &OnefileArgs,
    context: &ProjectContext,
) -> Result<(SingleFileScope, Option<String>)> {
    if let Some(changed) = args.changed {
        let scope = match changed {
            ChangedScope::Uncommitted => SingleFileScope::Uncommitted,
            ChangedScope::LastExport => SingleFileScope::LastExport,
        };
        return Ok((scope, None));
    }
    Ok(match context.config.normalized_diff_export_mode() {
        "uncommitted" => (SingleFileScope::Uncommitted, None),
        "last_export" => (SingleFileScope::LastExport, None),
        "git_ref" if args.project.diff == Some(DiffMode::GitRef) => {
            return Err(CliError::message(
                "onefile cannot limit itself to a git ref; use --changed uncommitted or \
                 --changed last-export",
            ));
        }
        "git_ref" => (SingleFileScope::All, Some(GIT_REF_WARNING.to_string())),
        _ => (SingleFileScope::All, None),
    })
}

fn baseline(root: &Path, scope: SingleFileScope) -> Result<Option<Snapshot>> {
    if scope != SingleFileScope::LastExport {
        return Ok(None);
    }
    let connection = commands::open_history_db()?;
    Ok(homedeck_engine::load_last_snapshot(&connection, root)?)
}

/// The per-file choices, keyed the way the plan spells paths. A path that names no file
/// is an error: a mistyped `--exclude` would otherwise export the file in silence.
fn file_overrides(
    root: &Path,
    include: &[PathBuf],
    exclude: &[PathBuf],
) -> Result<HashMap<String, bool>> {
    let mut overrides = HashMap::new();
    let choices = include
        .iter()
        .map(|path| (path, true))
        .chain(exclude.iter().map(|path| (path, false)));
    for (requested, keep) in choices {
        let key = homedeck_engine::explain::plan_path(root, requested)?;
        let on_disk = homedeck_core::relative_from_stored(&key)
            .map(|relative| root.join(relative))
            .map_err(CliError::from_display)?;
        if !on_disk.is_file() {
            return Err(CliError::message(format!(
                "{} is not a file in the project",
                requested.display()
            )));
        }
        if overrides.insert(key, keep) == Some(!keep) {
            return Err(CliError::message(format!(
                "{} is both included and excluded",
                requested.display()
            )));
        }
    }
    Ok(overrides)
}

fn written_report(request: Request, outcome: SingleFileOutcome) -> OnefileReport {
    OnefileReport {
        request,
        parts: outcome.output_paths.len(),
        outputs: outcome
            .output_paths
            .iter()
            .map(|path| path.display().to_string())
            .collect(),
        files_written: outcome.files_written,
        skipped_binary: outcome.skipped_binary,
        skipped_too_large: outcome.skipped_too_large,
        skipped_unreadable: outcome.skipped_unreadable,
        excluded_by_plan: outcome.excluded_by_plan,
        excluded_by_scope: outcome.excluded_by_scope,
        redacted_substitutions: outcome.redacted_substitutions,
        bytes: outcome.output_bytes,
        estimated_tokens: outcome.estimated_tokens,
        warnings: outcome.warnings,
    }
}

fn print_written(report: &OnefileReport) {
    for path in &report.outputs {
        output::line(format!("Wrote {path}"));
    }
    output::line(format!(
        "  {} files, {}, about {} tokens ({} mode, {} redactions)",
        report.files_written,
        homedeck_tokens::format_bytes(report.bytes),
        report.estimated_tokens,
        report.request.safety_mode,
        report.redacted_substitutions
    ));
    print_skips(
        [
            report.skipped_binary,
            report.skipped_too_large,
            report.skipped_unreadable,
            report.excluded_by_plan,
            report.excluded_by_scope,
        ],
        &report.warnings,
    );
}

fn print_plan(report: &DryRunReport) {
    let plan = &report.plan;
    for file in &plan.files {
        output::line(format!(
            "{}  {}, about {} tokens",
            file.relative_path,
            homedeck_tokens::format_bytes(file.size_bytes),
            file.tokens
        ));
    }
    output::line(format!(
        "Would write {} files, {}, about {} tokens, in {} part(s) for {}",
        plan.files.len(),
        homedeck_tokens::format_bytes(plan.total_bytes),
        plan.estimated_tokens,
        plan.parts,
        report.request.output
    ));
    output::line("  nothing was written");
    print_skips(
        [
            plan.skipped_binary,
            plan.skipped_too_large,
            plan.skipped_unreadable,
            plan.excluded_by_plan,
            plan.excluded_by_scope,
        ],
        &plan.warnings,
    );
}

fn print_skips(counts: [usize; 5], warnings: &[String]) {
    let [binary, too_large, unreadable, by_plan, by_scope] = counts;
    output::line(format!(
        "  skipped: {binary} binary, {too_large} too large, {unreadable} unreadable; \
         {by_plan} excluded by the plan, {by_scope} outside the scope"
    ));
    for warning in warnings {
        output::note(format!("warning: {warning}"));
    }
}
