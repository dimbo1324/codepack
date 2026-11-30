use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum InventoryError {
    #[error("no destination folder: the Desktop could not be found, name one with --out")]
    NoDestination,

    #[error("cannot use {path} as the destination: {reason}")]
    Destination { path: PathBuf, reason: String },

    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("not running as administrator, and the run was asked not to continue without it")]
    AdministratorDeclined,

    #[error("unknown section: {0}")]
    UnknownSection(String),
}

pub type Result<T> = std::result::Result<T, InventoryError>;

/// Why one section stopped; only that section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SectionError {
    Failed(String),
    TimedOut,
    Cancelled,
}

impl SectionError {
    pub(crate) fn failed(reason: impl Into<String>) -> Self {
        Self::Failed(reason.into())
    }
}

pub(crate) type SectionResult = std::result::Result<(), SectionError>;
