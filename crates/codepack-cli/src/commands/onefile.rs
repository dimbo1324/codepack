//! `codepack onefile` — the whole project's readable source in one Markdown or text
//! file. The work is `codepack_engine::single_file`; this module resolves arguments
//! and renders the result.

use std::path::PathBuf;

use codepack_core::CancellationToken;
use codepack_engine::single_file::{
    PathStyle, SingleFileFormat, SingleFileJob, SingleFileOptions, default_file_name,
    export_single_file,
};
use serde::Serialize;

use crate::cli::{OnefileArgs, OnefileFormat, OnefilePaths};
use crate::commands;
use crate::error::Result;
use crate::exit::Outcome;
use crate::output::{self, Format};

#[derive(Debug, Serialize)]
pub(crate) struct OnefileReport {
    pub output: String,
    pub format: &'static str,
    pub safety_mode: String,
    pub files_written: usize,
    pub skipped_binary: usize,
    pub skipped_too_large: usize,
    pub skipped_unreadable: usize,
    pub excluded_by_plan: usize,
    pub redacted_substitutions: u32,
    pub bytes: u64,
}

pub(crate) fn run(args: &OnefileArgs, format: Format) -> Result<Outcome> {
    let context = commands::prepare(&args.project)?;
    let single_format = match args.format {
        OnefileFormat::Md => SingleFileFormat::Markdown,
        OnefileFormat::Txt => SingleFileFormat::Text,
    };
    let options = SingleFileOptions {
        format: single_format,
        path_style: match args.paths {
            OnefilePaths::Relative => PathStyle::Relative,
            OnefilePaths::Absolute => PathStyle::Absolute,
        },
        safety_mode: context.config.normalized_safe_export_mode().to_string(),
        ..SingleFileOptions::default()
    };
    let output_path = args.out.clone().unwrap_or_else(|| {
        codepack_core::desktop_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(default_file_name(&context.root, single_format))
    });

    let job = SingleFileJob {
        source_root: &context.root,
        config: &context.config,
        options: &options,
        previous_snapshot: None,
    };
    let outcome = export_single_file(&job, &output_path, &|_, _| {}, &CancellationToken::new())?;

    let report = OnefileReport {
        output: outcome.output_path.display().to_string(),
        format: single_format.extension(),
        safety_mode: options.safety_mode,
        files_written: outcome.files_written,
        skipped_binary: outcome.skipped_binary,
        skipped_too_large: outcome.skipped_too_large,
        skipped_unreadable: outcome.skipped_unreadable,
        excluded_by_plan: outcome.excluded_by_plan,
        redacted_substitutions: outcome.redacted_substitutions,
        bytes: outcome.output_bytes,
    };
    if format.is_json() {
        output::emit_json("onefile", &report)?;
    } else {
        output::line(format!("Wrote {}", report.output));
        output::line(format!(
            "  {} files, {} ({} mode, {} redactions)",
            report.files_written,
            codepack_tokens::format_bytes(report.bytes),
            report.safety_mode,
            report.redacted_substitutions
        ));
        output::line(format!(
            "  skipped: {} binary, {} too large, {} unreadable; {} excluded by the plan",
            report.skipped_binary,
            report.skipped_too_large,
            report.skipped_unreadable,
            report.excluded_by_plan
        ));
    }
    Ok(if report.skipped_unreadable > 0 {
        Outcome::Incomplete
    } else {
        Outcome::Success
    })
}
