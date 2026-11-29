//! The one rendering pass. Planning, writing to files and rendering to a string all run
//! it, differing only in the [`Sink`] the text goes to, so an estimate and an output
//! cannot drift apart. One file's content is held at a time.

use std::path::{Path, PathBuf};

use codepack_core::{CancellationToken, classify::ABSOLUTE_MAX_TEXT_FILE_READ_BYTES};
use codepack_scanner::PlannedFile;
use codepack_security::Redactor;
use codepack_tokens::estimate_tokens_fallback;

use crate::error::{EngineError, Result};
use crate::relpath::to_relative_path;
use crate::text_dump::count_redaction_markers;

use super::options::{PathStyle, SingleFileJob};
use super::read::{self, Skip};
use super::render::{self, FileBlock};
use super::select::Selection;
use super::tree::render_tree;

/// Where the document goes. [`Sink::start_part`] is called before the first write and
/// again whenever the split limit opens a new part.
pub(super) trait Sink {
    fn start_part(&mut self) -> Result<()>;
    fn write(&mut self, text: &str) -> Result<()>;
}

/// Discards the text: what planning uses.
pub(super) struct Discard;

impl Sink for Discard {
    fn start_part(&mut self) -> Result<()> {
        Ok(())
    }

    fn write(&mut self, _text: &str) -> Result<()> {
        Ok(())
    }
}

#[derive(Debug, Default)]
pub(super) struct Composition {
    pub(super) files_written: usize,
    pub(super) skipped_binary: usize,
    pub(super) skipped_too_large: usize,
    pub(super) skipped_unreadable: usize,
    pub(super) redacted_substitutions: u32,
    pub(super) total_bytes: u64,
    pub(super) parts: usize,
    pub(super) warnings: Vec<String>,
}

impl Composition {
    fn skip(&mut self, reason: Skip) {
        match reason {
            Skip::Binary => self.skipped_binary += 1,
            Skip::TooLarge => self.skipped_too_large += 1,
            Skip::Unreadable => self.skipped_unreadable += 1,
        }
    }

    pub(super) fn estimated_tokens(&self) -> u64 {
        estimate_tokens_fallback(self.total_bytes)
    }
}

/// One file that reached the document, for a caller that lists them.
pub(super) struct Written<'a> {
    pub(super) relative_path: &'a str,
    pub(super) size_bytes: u64,
    pub(super) block_bytes: u64,
}

struct Source<'a> {
    planned: &'a PlannedFile,
    relative: PathBuf,
    absolute: PathBuf,
    /// `/`-separated, relative to the project.
    shown: String,
}

fn sources<'a>(root: &Path, files: &'a [PlannedFile]) -> impl Iterator<Item = Source<'a>> {
    files.iter().map(move |planned| {
        let relative = to_relative_path(&planned.relative_path);
        Source {
            planned,
            absolute: root.join(&relative),
            shown: display_relative(&relative),
            relative,
        }
    })
}

struct Parts<'a> {
    sink: &'a mut dyn Sink,
    limit: Option<u64>,
    /// Bytes in the part being filled.
    filled: u64,
    count: usize,
    total: u64,
}

impl Parts<'_> {
    fn start(&mut self) -> Result<()> {
        self.sink.start_part()?;
        self.count += 1;
        self.filled = 0;
        Ok(())
    }

    fn write(&mut self, text: &str) -> Result<()> {
        self.sink.write(text)?;
        self.filled += text.len() as u64;
        self.total += text.len() as u64;
        Ok(())
    }

    /// The limit `bytes` would be estimated to exceed, if any.
    fn exceeded_by(&self, bytes: u64) -> Option<u64> {
        self.limit
            .filter(|limit| estimate_tokens_fallback(bytes) > *limit)
    }
}

pub(super) fn compose(
    job: &SingleFileJob<'_>,
    selection: &Selection,
    sink: &mut dyn Sink,
    on_file: &mut dyn FnMut(Written<'_>),
    on_progress: &dyn Fn(usize, usize),
    cancel: &CancellationToken,
) -> Result<Composition> {
    let options = job.options;
    let size_limit = job
        .config
        .effective_max_text_file_bytes()
        .unwrap_or(ABSOLUTE_MAX_TEXT_FILE_READ_BYTES)
        .min(ABSOLUTE_MAX_TEXT_FILE_READ_BYTES);
    let redactor =
        (selection.safety_mode != "full").then(|| Redactor::new(job.config.redaction_labels));

    let mut composition = Composition::default();
    let mut parts = Parts {
        sink,
        limit: options.split_max_tokens,
        filled: 0,
        count: 0,
        total: 0,
    };
    parts.start()?;

    if options.include_tree {
        // The tree precedes the content, so what will be skipped is judged first.
        let mut listed = Vec::with_capacity(selection.files.len());
        for source in sources(job.source_root, &selection.files) {
            if cancel.is_cancelled() {
                return Err(EngineError::Cancelled);
            }
            if read::classify(&source.absolute, source.planned.size, size_limit).is_ok() {
                listed.push(source.shown);
            }
        }
        let tree = render_tree(
            options.format,
            &root_label(job.source_root, options.path_style),
            listed.iter().map(String::as_str),
        );
        if let Some(limit) = parts.exceeded_by(tree.len() as u64) {
            composition.warnings.push(format!(
                "the project tree alone is about {} tokens, over the limit of {limit}",
                estimate_tokens_fallback(tree.len() as u64)
            ));
        }
        parts.write(&tree)?;
    }

    let total = selection.files.len();
    for (index, source) in sources(job.source_root, &selection.files).enumerate() {
        if cancel.is_cancelled() {
            return Err(EngineError::Cancelled);
        }
        match read::read_text(&source.absolute, source.planned.size, size_limit) {
            Ok(text) => {
                let content = match &redactor {
                    Some(redactor) => {
                        let redacted = redactor.redact_secrets(&text);
                        composition.redacted_substitutions += count_redaction_markers(&redacted);
                        redacted
                    }
                    None => text,
                };
                let path = match options.path_style {
                    PathStyle::Relative => source.shown.clone(),
                    PathStyle::Absolute => source.absolute.display().to_string(),
                };
                let block = FileBlock {
                    path: &path,
                    extension_source: &source.relative,
                    content: &content,
                };
                let mut rendered = render::render_block(options.format, &block, parts.filled == 0);
                if parts.filled > 0
                    && parts
                        .exceeded_by(parts.filled + rendered.len() as u64)
                        .is_some()
                {
                    parts.start()?;
                    rendered = render::render_block(options.format, &block, true);
                }
                let block_bytes = rendered.len() as u64;
                if let Some(limit) = parts.exceeded_by(block_bytes) {
                    composition.warnings.push(format!(
                        "{} alone is about {} tokens, over the limit of {limit}; it has a \
                         part of its own",
                        source.shown,
                        estimate_tokens_fallback(block_bytes)
                    ));
                }
                parts.write(&rendered)?;
                composition.files_written += 1;
                on_file(Written {
                    relative_path: &source.shown,
                    size_bytes: source.planned.size,
                    block_bytes,
                });
            }
            Err(reason) => composition.skip(reason),
        }
        on_progress(index + 1, total);
    }

    composition.total_bytes = parts.total;
    composition.parts = parts.count;
    Ok(composition)
}

/// The tree's first line: the folder's name, or its full location when paths are
/// absolute anyway.
fn root_label(source_root: &Path, style: PathStyle) -> String {
    match style {
        PathStyle::Relative => super::project_name(source_root),
        PathStyle::Absolute => source_root.display().to_string(),
    }
}

fn display_relative(relative: &Path) -> String {
    relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}
