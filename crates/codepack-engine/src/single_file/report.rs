//! What a single-file export reports back. Counts are per file; bytes are always the
//! output's own (invariant I4), with the token estimate beside them.

use std::path::PathBuf;

use serde::Serialize;

/// One file the document would hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SingleFilePlanFile {
    /// `/`-separated and relative to the project, whatever the path style.
    pub relative_path: String,
    /// The source file's size on disk.
    pub size_bytes: u64,
    /// Estimated tokens of the file's block in the output.
    pub tokens: u64,
}

/// What an export would write, computed by rendering it without writing anything.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SingleFilePlan {
    pub files: Vec<SingleFilePlanFile>,
    /// Bytes of the whole output, every part and the tree included.
    pub total_bytes: u64,
    /// Estimate for `total_bytes`.
    pub estimated_tokens: u64,
    pub parts: usize,
    pub skipped_binary: usize,
    pub skipped_too_large: usize,
    pub skipped_unreadable: usize,
    /// Files the ignore rules, the safety mode or the token budget left out.
    pub excluded_by_plan: usize,
    /// Files outside the chosen scope.
    pub excluded_by_scope: usize,
    pub redacted_substitutions: u32,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SingleFileOutcome {
    /// The first of `output_paths`.
    pub output_path: PathBuf,
    /// Every file written, in part order.
    pub output_paths: Vec<PathBuf>,
    pub files_written: usize,
    pub skipped_binary: usize,
    pub skipped_too_large: usize,
    pub skipped_unreadable: usize,
    pub excluded_by_plan: usize,
    pub excluded_by_scope: usize,
    pub redacted_substitutions: u32,
    /// Bytes of all written files together.
    pub output_bytes: u64,
    pub estimated_tokens: u64,
    pub warnings: Vec<String>,
}

/// The document as a string, for the clipboard.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SingleFileText {
    pub text: String,
    pub bytes: u64,
    pub estimated_tokens: u64,
    pub files_written: usize,
    pub skipped_binary: usize,
    pub skipped_too_large: usize,
    pub skipped_unreadable: usize,
    pub excluded_by_plan: usize,
    pub excluded_by_scope: usize,
    pub redacted_substitutions: u32,
    pub warnings: Vec<String>,
}
