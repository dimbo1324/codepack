//! What a single-file export is asked to do.

use std::collections::HashMap;
use std::path::Path;

use homedeck_core::config::Config;
use homedeck_diff::Snapshot;
use serde::{Deserialize, Serialize};

/// Container the project is written into. Markdown is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SingleFileFormat {
    #[default]
    #[serde(rename = "md")]
    Markdown,
    #[serde(rename = "txt")]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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

/// Which of the plan's files are written. The scope replaces
/// `Config::diff_export_mode`, as [`SingleFileOptions::safety_mode`] replaces the
/// configured safety mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SingleFileScope {
    #[default]
    All,
    /// Modified and untracked files of the Git working tree.
    Uncommitted,
    /// Added and modified since the last successful export
    /// ([`SingleFileJob::previous_snapshot`]).
    LastExport,
}

impl SingleFileScope {
    /// The spelling `Config::diff_export_mode` and the front ends use.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Uncommitted => "uncommitted",
            Self::LastExport => "last_export",
        }
    }
}

/// `safety_mode` is one of the export safety modes: `full` (everything, unredacted),
/// `balanced` (credential files excluded, secrets redacted) or `safe` (every sensitive
/// file excluded, secrets redacted). Unknown values fall back to `safe`.
///
/// Deserializes from the front ends' request object; an absent field takes its default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SingleFileOptions {
    pub format: SingleFileFormat,
    pub path_style: PathStyle,
    pub safety_mode: String,
    /// Start the document with a tree of the files it holds.
    pub include_tree: bool,
    /// Split the output so that each part is estimated at no more than this many
    /// tokens. A file is never cut: one too large for the limit gets its own part.
    pub split_max_tokens: Option<u64>,
    pub scope: SingleFileScope,
    /// Per-file choices, `true` to include and `false` to leave out, keyed by relative
    /// path. The archive export's mechanism with the same precedence: an inclusion
    /// beats ignore rules and the token budget, and never the safety mode.
    pub file_overrides: HashMap<String, bool>,
}

impl Default for SingleFileOptions {
    fn default() -> Self {
        Self {
            format: SingleFileFormat::default(),
            path_style: PathStyle::default(),
            safety_mode: homedeck_core::config::DEFAULT_SAFE_EXPORT_MODE.to_string(),
            include_tree: false,
            split_max_tokens: None,
            scope: SingleFileScope::default(),
            file_overrides: HashMap::new(),
        }
    }
}

/// One single-file export: the project, its configuration and the choices made for it.
#[derive(Debug, Clone, Copy)]
pub struct SingleFileJob<'a> {
    pub source_root: &'a Path,
    pub config: &'a Config,
    pub options: &'a SingleFileOptions,
    /// The baseline for [`SingleFileScope::LastExport`], from
    /// [`crate::load_last_snapshot`]; ignored by the other scopes. Without one every
    /// file is included, with a warning.
    pub previous_snapshot: Option<&'a Snapshot>,
}
