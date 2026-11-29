//! The flag values that mirror a `Config` string field.

use clap::ValueEnum;

/// Mirrors `homedeck_core::config::valid_sets::SAFE_EXPORT_MODES`. Spelled out as an
/// enum so `clap` rejects a bad value with a usage error (exit code 2) and lists the
/// valid ones, rather than letting it reach `Config` normalization, which would quietly
/// fall back to a default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum SafeMode {
    /// Exclude the most; safest to share.
    Safe,
    /// The default balance.
    Balanced,
    /// Exclude nothing on safety grounds.
    Full,
}

impl SafeMode {
    pub(crate) fn as_config_value(self) -> &'static str {
        match self {
            Self::Safe => "safe",
            Self::Balanced => "balanced",
            Self::Full => "full",
        }
    }
}

/// Mirrors `homedeck_core::config::valid_sets::ARCHIVE_FORMATS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum ArchiveFormat {
    /// The default. What every earlier release produced.
    Zip,
    /// Smaller archives, at some cost in time. Needs nothing installed to write or to
    /// read back; carries no Unix file permissions.
    #[value(name = "7z")]
    SevenZip,
    /// Written, and read back, by an installed RAR tool (WinRAR's `Rar.exe`/`UnRAR.exe`,
    /// or `rar`/`unrar` on Linux/macOS). Refused with instructions when none is
    /// installed.
    Rar,
}

impl ArchiveFormat {
    pub(crate) fn as_config_value(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::SevenZip => "7z",
            Self::Rar => "rar",
        }
    }
}

/// Mirrors `homedeck_core::config::valid_sets::DIFF_EXPORT_MODES`, for the same reason
/// as [`SafeMode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum DiffMode {
    /// Every file the rules include.
    All,
    /// Only what changed since the last successful export.
    LastExport,
    /// Only what changed against a git ref.
    GitRef,
    /// Only what is uncommitted.
    Uncommitted,
}

impl DiffMode {
    pub(crate) fn as_config_value(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::LastExport => "last_export",
            Self::GitRef => "git_ref",
            Self::Uncommitted => "uncommitted",
        }
    }
}
