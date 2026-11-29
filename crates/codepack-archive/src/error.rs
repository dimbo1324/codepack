//! Crate-wide error type and `Result` alias.

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ArchiveError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("cannot walk {path}: {source}")]
    Walk {
        path: PathBuf,
        #[source]
        source: walkdir::Error,
    },

    #[error("zip error for {path}: {source}")]
    Zip {
        path: PathBuf,
        #[source]
        source: zip::result::ZipError,
    },

    #[error("cannot serialize archive report: {0}")]
    Serialize(#[from] serde_json::Error),

    #[error("7z error for {path}: {source}")]
    SevenZip {
        path: PathBuf,
        #[source]
        source: sevenz_rust2::Error,
    },

    /// RAR was asked for and no RAR tool is installed. The message says how to get one,
    /// because RAR cannot be written without it (see `crate::rar`).
    #[error(
        "RAR needs the rar command-line tool from RARLAB: install WinRAR on Windows or          rar on Linux/macOS, or point CODEPACK_RAR at the executable. Zip and 7z need nothing."
    )]
    RarToolMissing,

    #[error("cannot run the RAR tool {tool}: {source}")]
    RarLaunch {
        tool: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("the RAR tool failed (exit code {code:?}): {stderr}")]
    RarFailed { code: Option<i32>, stderr: String },

    #[error("unsafe archive member path: {member}")]
    UnsafeMemberPath { member: String },

    /// The archive expands past what a caller allowed. A distinct variant, and one that
    /// names the ceiling: a refusal a user cannot act on is barely better than the
    /// failure it prevented.
    #[error(
        "{archive} expands past the {limit} limit of {allowed}; extraction stopped. \
         A bundle this large is either not a codepack bundle or is deliberately \
         oversized."
    )]
    ExtractionTooLarge {
        archive: PathBuf,
        limit: &'static str,
        allowed: String,
    },

    /// The caller cancelled mid-archive. A distinct variant rather than a generic
    /// failure because the caller must be able to tell "you stopped this" from
    /// "something broke", and report it as neither an error nor a success.
    #[error("archiving was cancelled")]
    Cancelled,

    /// A `.7z` or `.rar` bundle handed to `verify`, `handoff`, the desktop app, or an
    /// MCP resource — all of which read bundles as ZIP. Writing these formats is
    /// one-directional by design; named here rather than surfacing as an opaque ZIP
    /// parse failure.
    #[error(
        "{path} is a {format} archive: writing {format} is one-directional, so verify,          handoff, the desktop app, and MCP cannot read one back. Extract it with a          {format} tool and point this at the extracted folder instead, or export with the          default zip format."
    )]
    CannotReopen { path: PathBuf, format: &'static str },
}

pub type Result<T> = std::result::Result<T, ArchiveError>;
