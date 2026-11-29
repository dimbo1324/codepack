//! Single-file export: the whole project's readable source written into one Markdown
//! or plain-text file, each file introduced by its path.
//!
//! File selection is the export plan's ([`crate::plan_export`]), so ignore rules,
//! `.exportignore`, stack-specific build directories and the chosen safety mode decide
//! exactly what the archive export would have included. Binary content is detected by
//! sniffing rather than by extension, so a text file with an unusual extension is kept.
//!
//! The output is written to a `.partial` sibling and renamed into place only when it is
//! complete, so a cancelled or failed run never leaves a truncated file under the real
//! name, and never replaces an earlier good one.

mod render;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use codepack_core::config::Config;
use codepack_core::{CancellationToken, classify::ABSOLUTE_MAX_TEXT_FILE_READ_BYTES};
use codepack_scanner::looks_binary;
use codepack_security::Redactor;

use crate::decode::{decode_best_effort, peek_sample};
use crate::error::{EngineError, Result, ensure_destination_outside};
use crate::relpath::to_relative_path;
use crate::text_dump::count_redaction_markers;

pub use render::{FileBlock, language_for};

/// Container the project is written into. Markdown is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SingleFileFormat {
    #[default]
    Markdown,
    Text,
}

impl SingleFileFormat {
    /// Anything other than `txt`/`text` is Markdown, matching how `Config` normalises.
    #[must_use]
    pub fn from_value(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "txt" | "text" => Self::Text,
            _ => Self::Markdown,
        }
    }

    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Markdown => "md",
            Self::Text => "txt",
        }
    }
}

/// How each file's location is written. Relative is the default: it is portable and
/// does not disclose the local directory layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PathStyle {
    #[default]
    Relative,
    Absolute,
}

impl PathStyle {
    #[must_use]
    pub fn from_value(value: &str) -> Self {
        if value.trim().eq_ignore_ascii_case("absolute") {
            Self::Absolute
        } else {
            Self::Relative
        }
    }
}

/// `safety_mode` is one of the export safety modes: `full` (everything, unredacted),
/// `balanced` (credential files excluded, secrets redacted) or `safe` (every sensitive
/// file excluded, secrets redacted). Unknown values fall back to `safe`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SingleFileOptions {
    pub format: SingleFileFormat,
    pub path_style: PathStyle,
    pub safety_mode: String,
}

impl Default for SingleFileOptions {
    fn default() -> Self {
        Self {
            format: SingleFileFormat::default(),
            path_style: PathStyle::default(),
            safety_mode: codepack_core::config::DEFAULT_SAFE_EXPORT_MODE.to_string(),
        }
    }
}

/// Counts are per file. Bytes are the finished file's size on disk (invariant I4).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SingleFileOutcome {
    pub output_path: PathBuf,
    pub files_written: usize,
    pub skipped_binary: usize,
    pub skipped_too_large: usize,
    pub skipped_unreadable: usize,
    pub excluded_by_plan: usize,
    pub redacted_substitutions: u32,
    pub output_bytes: u64,
}

/// Default file name for a project: `<project>-source.<ext>`.
#[must_use]
pub fn default_file_name(source_root: &Path, format: SingleFileFormat) -> String {
    let project = source_root
        .file_name()
        .map(|name| crate::sanitize_name(&name.to_string_lossy()))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "project".to_string());
    format!("{project}-source.{}", format.extension())
}

/// Writes the project into `output_path`. `on_progress(done, total)` is called after
/// every file; it must not block.
pub fn export_single_file(
    source_root: &Path,
    output_path: &Path,
    config: &Config,
    options: &SingleFileOptions,
    on_progress: &dyn Fn(usize, usize),
    cancel: &CancellationToken,
) -> Result<SingleFileOutcome> {
    ensure_destination_outside(source_root, output_path)?;

    let mut plan_config = config.clone();
    plan_config.safe_export_mode = options.safety_mode.clone();
    let safety_mode = plan_config.normalized_safe_export_mode().to_string();
    let plan = crate::plan_export(source_root, &plan_config, &HashMap::new(), None, cancel)?;
    let mut files = plan.export_plan.included_files;
    files.sort_by_key(|item| item.relative_path.to_lowercase());

    let redactor = (safety_mode != "full").then(|| Redactor::new(config.redaction_labels));
    let size_limit = config
        .effective_max_text_file_bytes()
        .unwrap_or(ABSOLUTE_MAX_TEXT_FILE_READ_BYTES)
        .min(ABSOLUTE_MAX_TEXT_FILE_READ_BYTES);

    let partial = partial_path(output_path);
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|source| io_error(parent, source))?;
    }
    let handle = fs::File::create(&partial).map_err(|source| io_error(&partial, source))?;
    let mut out = BufWriter::new(handle);

    let mut outcome = SingleFileOutcome {
        output_path: output_path.to_path_buf(),
        excluded_by_plan: plan.export_plan.excluded_files.len(),
        ..SingleFileOutcome::default()
    };
    let total = files.len();
    let result = (|| -> Result<()> {
        for (index, item) in files.iter().enumerate() {
            if cancel.is_cancelled() {
                return Err(EngineError::Cancelled);
            }
            let relative = to_relative_path(&item.relative_path);
            let absolute = source_root.join(&relative);
            match read_text(&absolute, item.size, size_limit) {
                ReadOutcome::Text(text) => {
                    let content = match &redactor {
                        Some(redactor) => {
                            let redacted = redactor.redact_secrets(&text);
                            outcome.redacted_substitutions += count_redaction_markers(&redacted);
                            redacted
                        }
                        None => text,
                    };
                    let shown = match options.path_style {
                        PathStyle::Relative => display_relative(&relative),
                        PathStyle::Absolute => absolute.display().to_string(),
                    };
                    let block = FileBlock {
                        path: &shown,
                        extension_source: &relative,
                        content: &content,
                    };
                    let rendered = render::render_block(options.format, &block, index == 0);
                    out.write_all(rendered.as_bytes())
                        .map_err(|source| io_error(&partial, source))?;
                    outcome.files_written += 1;
                }
                ReadOutcome::Binary => outcome.skipped_binary += 1,
                ReadOutcome::TooLarge => outcome.skipped_too_large += 1,
                ReadOutcome::Unreadable => outcome.skipped_unreadable += 1,
            }
            on_progress(index + 1, total);
        }
        out.flush().map_err(|source| io_error(&partial, source))
    })();

    drop(out);
    if let Err(error) = result {
        let _ = fs::remove_file(&partial);
        return Err(error);
    }
    fs::rename(&partial, output_path).map_err(|source| {
        let _ = fs::remove_file(&partial);
        io_error(output_path, source)
    })?;
    outcome.output_bytes = fs::metadata(output_path)
        .map(|meta| meta.len())
        .unwrap_or(0);
    Ok(outcome)
}

enum ReadOutcome {
    Text(String),
    Binary,
    TooLarge,
    Unreadable,
}

fn read_text(path: &Path, planned_size: u64, size_limit: u64) -> ReadOutcome {
    if planned_size > size_limit {
        return ReadOutcome::TooLarge;
    }
    match peek_sample(path) {
        Ok(sample) if looks_binary(&sample) => return ReadOutcome::Binary,
        Ok(_) => {}
        Err(_) => return ReadOutcome::Unreadable,
    }
    match fs::read(path) {
        Ok(raw) if raw.len() as u64 > size_limit => ReadOutcome::TooLarge,
        Ok(raw) => ReadOutcome::Text(decode_best_effort(&raw).0),
        Err(_) => ReadOutcome::Unreadable,
    }
}

fn display_relative(relative: &Path) -> String {
    relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn partial_path(output_path: &Path) -> PathBuf {
    let mut name = output_path
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_default();
    name.push(".partial");
    output_path.with_file_name(name)
}

fn io_error(path: &Path, source: std::io::Error) -> EngineError {
    EngineError::Io {
        path: path.to_path_buf(),
        source,
    }
}
