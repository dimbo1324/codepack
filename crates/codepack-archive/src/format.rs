//! [`ArchiveFormat`]: which container an archive is written as.
//!
//! Added 2026-07-30 (owner decision). **ZIP is the default everywhere**, so a config
//! that predates this choice keeps producing byte-for-byte what it produced before —
//! the split-set contract (invariant I5) is a ZIP contract and stays one unless a user
//! explicitly asks for something else.
//!
//! `rar` is written through an installed RAR tool (see [`crate::rar`]); without one it
//! is refused with instructions rather than silently replaced by another container.

use std::path::{Path, PathBuf};

use crate::error::{ArchiveError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArchiveFormat {
    #[default]
    Zip,
    SevenZip,
    /// Written by an installed RAR tool; see [`crate::rar`].
    Rar,
}

impl ArchiveFormat {
    /// Parses a `Config::archive_format` value. Anything unrecognised is [`Self::Zip`],
    /// matching how every other string field in `Config` normalizes.
    #[must_use]
    pub fn from_config_value(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            "7z" | "sevenzip" | "seven_zip" => Self::SevenZip,
            "rar" => Self::Rar,
            _ => Self::Zip,
        }
    }

    /// Guesses from a file name, for the places where the user names the file rather
    /// than the format (`codepack sanitize --archive out.7z`). `None` when the
    /// extension says nothing, so the caller can fall back to its own default rather
    /// than have one chosen for it.
    #[must_use]
    pub fn from_path(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_string_lossy().to_lowercase();
        match extension.as_str() {
            "zip" => Some(Self::Zip),
            "7z" => Some(Self::SevenZip),
            "rar" => Some(Self::Rar),
            _ => None,
        }
    }

    /// The value as it appears in `Config`, in `--json` output and on the command line.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::SevenZip => "7z",
            Self::Rar => "rar",
        }
    }

    /// File extension, without the dot. Same string as [`Self::as_str`] today, kept as
    /// its own method so a format whose name and extension differ does not have to
    /// change every call site.
    #[must_use]
    pub fn extension(self) -> &'static str {
        self.as_str()
    }

    /// The check every writer runs before touching the filesystem. Returns the RAR
    /// tool for [`Self::Rar`], `None` for the built-in containers.
    pub fn ensure_available(self) -> Result<Option<PathBuf>> {
        match self {
            Self::Zip | Self::SevenZip => Ok(None),
            Self::Rar => crate::rar::RarAvailability::detect()
                .tool
                .map(Some)
                .ok_or(ArchiveError::RarToolMissing),
        }
    }

    /// The check every bundle-opening consumer runs before attempting to extract
    /// `path` — `verify`, `handoff`, the desktop app's bundle-opening commands, and the
    /// MCP resource reader all go through this rather than discovering a 7z file the
    /// hard way, as a ZIP parse failure with no explanation (audit 2026-09-07, Q-2).
    /// `None` from [`Self::from_path`] (an unrecognised or absent extension) is not
    /// rejected here — the caller's own ZIP-reading attempt is still the right way to
    /// find out whether an extensionless or oddly-named file is actually a bundle.
    pub fn ensure_reopenable(path: &Path) -> Result<()> {
        match Self::from_path(path) {
            Some(format @ (Self::SevenZip | Self::Rar)) => Err(ArchiveError::CannotReopen {
                path: path.to_path_buf(),
                format: format.as_str(),
            }),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_values_round_trip() {
        for format in [
            ArchiveFormat::Zip,
            ArchiveFormat::SevenZip,
            ArchiveFormat::Rar,
        ] {
            assert_eq!(ArchiveFormat::from_config_value(format.as_str()), format);
        }
    }

    #[test]
    fn an_unrecognised_config_value_is_zip_not_a_failure() {
        // Same rule as every other string field in `Config`: normalize, do not reject.
        assert_eq!(
            ArchiveFormat::from_config_value("tar.gz"),
            ArchiveFormat::Zip
        );
        assert_eq!(ArchiveFormat::from_config_value(""), ArchiveFormat::Zip);
        assert_eq!(ArchiveFormat::default(), ArchiveFormat::Zip);
    }

    #[test]
    fn parsing_is_case_and_whitespace_insensitive() {
        assert_eq!(
            ArchiveFormat::from_config_value(" 7Z "),
            ArchiveFormat::SevenZip
        );
        assert_eq!(ArchiveFormat::from_config_value("RAR"), ArchiveFormat::Rar);
    }

    #[test]
    fn a_file_name_decides_the_format_when_it_says_anything() {
        assert_eq!(
            ArchiveFormat::from_path(Path::new("out.7z")),
            Some(ArchiveFormat::SevenZip)
        );
        assert_eq!(
            ArchiveFormat::from_path(Path::new("out.ZIP")),
            Some(ArchiveFormat::Zip)
        );
        assert_eq!(
            ArchiveFormat::from_path(Path::new("out.rar")),
            Some(ArchiveFormat::Rar)
        );
        // Says nothing — the caller keeps its own default rather than being given one.
        assert_eq!(ArchiveFormat::from_path(Path::new("out")), None);
        assert_eq!(ArchiveFormat::from_path(Path::new("out.tar")), None);
    }

    #[test]
    fn the_built_in_formats_need_no_tool() {
        assert_eq!(ArchiveFormat::Zip.ensure_available().unwrap(), None);
        assert_eq!(ArchiveFormat::SevenZip.ensure_available().unwrap(), None);
    }

    #[test]
    fn a_rar_bundle_is_rejected_by_name_before_extraction() {
        let error = ArchiveFormat::ensure_reopenable(Path::new("bundle.rar")).unwrap_err();
        assert!(error.to_string().contains("rar"), "{error}");
    }

    #[test]
    fn a_7z_bundle_is_rejected_by_name_before_any_extraction_is_attempted() {
        let error = ArchiveFormat::ensure_reopenable(Path::new("bundle.7z")).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("7z"), "{message}");
        assert!(message.contains("one-directional"), "{message}");
        assert!(
            message.contains("verify") && message.contains("handoff"),
            "the message should name what actually cannot read it back: {message}"
        );
    }

    #[test]
    fn a_zip_bundle_passes_the_reopen_check() {
        ArchiveFormat::ensure_reopenable(Path::new("bundle.zip")).unwrap();
    }

    #[test]
    fn an_unrecognised_extension_is_not_rejected_here() {
        // The caller's own ZIP-reading attempt is still the right way to find out
        // whether an extensionless or oddly-named file is actually a bundle.
        ArchiveFormat::ensure_reopenable(Path::new("bundle")).unwrap();
        ArchiveFormat::ensure_reopenable(Path::new("bundle.bin")).unwrap();
    }

    /// The core's list must agree with this type, or the UI would offer a format the
    /// archiver cannot parse, or hide one it supports.
    #[test]
    fn the_core_valid_set_matches_this_type() {
        use codepack_core::config::ARCHIVE_FORMATS;

        for name in ARCHIVE_FORMATS {
            assert_eq!(ArchiveFormat::from_config_value(name).as_str(), *name);
        }
    }
}
