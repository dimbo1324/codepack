//! Single-file export: the project's readable source written into one Markdown or
//! plain-text file, each file introduced by its path — or into several, when a token
//! limit asks for a split.
//!
//! File selection is the export plan's ([`crate::plan_export`]), so ignore rules,
//! `.exportignore`, stack-specific build directories and the chosen safety mode decide
//! exactly what the archive export would have included. Binary content is detected by
//! sniffing rather than by extension, so a text file with an unusual extension is kept.
//!
//! Planning, writing and rendering to a string share one rendering pass ([`compose`]).
//! Output is staged beside its destination and renamed into place only when all of it
//! is complete, so a cancelled or failed run never leaves a truncated file or half a
//! set of parts under the real names, and never replaces an earlier good export.

mod compose;
mod options;
mod parts;
mod read;
mod render;
mod report;
mod select;
#[cfg(test)]
mod tests;
mod tree;

use std::path::Path;

use homedeck_core::CancellationToken;

use crate::error::{EngineError, Result, ensure_destination_outside};

pub use options::{PathStyle, SingleFileFormat, SingleFileJob, SingleFileOptions, SingleFileScope};
pub use render::{FileBlock, language_for};
pub use report::{SingleFileOutcome, SingleFilePlan, SingleFilePlanFile, SingleFileText};

use compose::{Discard, Sink, compose};
use select::select;

/// The largest document [`render_single_file_to_string`] is meant to be asked for when
/// the text goes to the clipboard; beyond it, applications that paste it stall.
pub const CLIPBOARD_MAX_BYTES: u64 = 8 * 1024 * 1024;

const STRING_SPLIT_WARNING: &str =
    "splitting applies to files only; the text was rendered as one document";

/// Default file name for a project: `<project>-source.<ext>`.
#[must_use]
pub fn default_file_name(source_root: &Path, format: SingleFileFormat) -> String {
    format!(
        "{}-source.{}",
        project_name(source_root),
        format.extension()
    )
}

fn project_name(source_root: &Path) -> String {
    source_root
        .file_name()
        .map(|name| crate::sanitize_name(&name.to_string_lossy()))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "project".to_string())
}

fn validate(job: &SingleFileJob<'_>) -> Result<()> {
    if job.options.split_max_tokens == Some(0) {
        return Err(EngineError::ZeroSplitLimit);
    }
    Ok(())
}

/// Says what [`export_single_file`] would write, without writing anything. It reads and
/// renders every file, so its byte and token figures are the output's own.
pub fn plan_single_file(
    job: &SingleFileJob<'_>,
    cancel: &CancellationToken,
) -> Result<SingleFilePlan> {
    validate(job)?;
    let selection = select(job, cancel)?;
    let mut files = Vec::with_capacity(selection.files.len());
    let composition = compose(
        job,
        &selection,
        &mut Discard,
        &mut |written| {
            files.push(SingleFilePlanFile {
                relative_path: written.relative_path.to_string(),
                size_bytes: written.size_bytes,
                tokens: homedeck_tokens::estimate_tokens_fallback(written.block_bytes),
            });
        },
        &|_, _| {},
        cancel,
    )?;
    let mut warnings = selection.warnings;
    let estimated_tokens = composition.estimated_tokens();
    warnings.extend(composition.warnings);
    Ok(SingleFilePlan {
        files,
        total_bytes: composition.total_bytes,
        estimated_tokens,
        parts: composition.parts,
        skipped_binary: composition.skipped_binary,
        skipped_too_large: composition.skipped_too_large,
        skipped_unreadable: composition.skipped_unreadable,
        excluded_by_plan: selection.excluded_by_plan,
        excluded_by_scope: selection.excluded_by_scope,
        redacted_substitutions: composition.redacted_substitutions,
        warnings,
    })
}

/// Writes the project to `output_path`, or to `<stem>.part<N>.<ext>` files beside it
/// when the split limit calls for more than one. `on_progress(done, total)` is called
/// after every file; it must not block.
pub fn export_single_file(
    job: &SingleFileJob<'_>,
    output_path: &Path,
    on_progress: &dyn Fn(usize, usize),
    cancel: &CancellationToken,
) -> Result<SingleFileOutcome> {
    validate(job)?;
    ensure_destination_outside(job.source_root, output_path)?;
    let selection = select(job, cancel)?;

    let mut files = parts::PartFiles::new(output_path)?;
    let composition = compose(
        job,
        &selection,
        &mut files,
        &mut |_| {},
        on_progress,
        cancel,
    )?;
    if cancel.is_cancelled() {
        return Err(EngineError::Cancelled);
    }
    let output_paths = files.commit()?;

    let estimated_tokens = composition.estimated_tokens();
    let mut warnings = selection.warnings;
    warnings.extend(composition.warnings);
    let leftovers = parts::leftovers(output_path, output_paths.len());
    if !leftovers.is_empty() {
        let names: Vec<String> = leftovers
            .iter()
            .filter_map(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        warnings.push(format!(
            "files from an earlier export remain beside this one: {}",
            names.join(", ")
        ));
    }
    Ok(SingleFileOutcome {
        output_path: output_paths
            .first()
            .cloned()
            .unwrap_or_else(|| output_path.to_path_buf()),
        output_paths,
        files_written: composition.files_written,
        skipped_binary: composition.skipped_binary,
        skipped_too_large: composition.skipped_too_large,
        skipped_unreadable: composition.skipped_unreadable,
        excluded_by_plan: selection.excluded_by_plan,
        excluded_by_scope: selection.excluded_by_scope,
        redacted_substitutions: composition.redacted_substitutions,
        output_bytes: composition.total_bytes,
        estimated_tokens,
        warnings,
    })
}

/// A document held in memory, refused as soon as it would pass `max_bytes`.
struct Bounded {
    text: String,
    max_bytes: u64,
}

impl Sink for Bounded {
    fn start_part(&mut self) -> Result<()> {
        Ok(())
    }

    fn write(&mut self, text: &str) -> Result<()> {
        if (self.text.len() as u64).saturating_add(text.len() as u64) > self.max_bytes {
            return Err(EngineError::SingleFileTooLarge {
                limit: self.max_bytes,
            });
        }
        self.text.push_str(text);
        Ok(())
    }
}

/// Renders the document as one string of at most `max_bytes` (for the clipboard,
/// [`CLIPBOARD_MAX_BYTES`]). A split limit does not apply.
pub fn render_single_file_to_string(
    job: &SingleFileJob<'_>,
    max_bytes: u64,
    cancel: &CancellationToken,
) -> Result<SingleFileText> {
    validate(job)?;
    let whole = SingleFileOptions {
        split_max_tokens: None,
        ..job.options.clone()
    };
    let job_without_split = SingleFileJob {
        options: &whole,
        ..*job
    };
    let selection = select(&job_without_split, cancel)?;
    let mut sink = Bounded {
        text: String::new(),
        max_bytes,
    };
    let composition = compose(
        &job_without_split,
        &selection,
        &mut sink,
        &mut |_| {},
        &|_, _| {},
        cancel,
    )?;

    let estimated_tokens = composition.estimated_tokens();
    let mut warnings = selection.warnings;
    warnings.extend(composition.warnings);
    if job.options.split_max_tokens.is_some() {
        warnings.push(STRING_SPLIT_WARNING.to_string());
    }
    Ok(SingleFileText {
        bytes: composition.total_bytes,
        text: sink.text,
        estimated_tokens,
        files_written: composition.files_written,
        skipped_binary: composition.skipped_binary,
        skipped_too_large: composition.skipped_too_large,
        skipped_unreadable: composition.skipped_unreadable,
        excluded_by_plan: selection.excluded_by_plan,
        excluded_by_scope: selection.excluded_by_scope,
        redacted_substitutions: composition.redacted_substitutions,
        warnings,
    })
}
