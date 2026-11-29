use std::path::{Path, PathBuf};

use crate::error::{CliError, Result};

/// Where the bundle's content was found, and what kind of thing it was.
pub(super) enum Opened {
    /// Already on disk; nothing to clean up.
    Directory(PathBuf),
    /// Unpacked into a temporary directory that disappears when this is dropped.
    Extracted {
        directory: tempfile::TempDir,
        kind: &'static str,
    },
}

impl Opened {
    pub(super) fn root(&self) -> &Path {
        match self {
            Self::Directory(path) => path,
            Self::Extracted { directory, .. } => directory.path(),
        }
    }

    pub(super) fn kind(&self) -> &'static str {
        match self {
            Self::Directory(_) => "directory",
            Self::Extracted { kind, .. } => kind,
        }
    }
}

/// Decides what `bundle` is and makes its content available as a directory.
pub(super) fn open(bundle: &Path) -> Result<Opened> {
    if bundle.is_dir() {
        // An archive set is a directory too, so the manifest is what tells them apart.
        if bundle.join("ARCHIVE_SET_MANIFEST.json").is_file() {
            let directory = temp_dir()?;
            codepack_archive::restore_archive_set(bundle, directory.path())
                .map_err(|error| CliError::message(error.to_string()))?;
            return Ok(Opened::Extracted {
                directory,
                kind: "archive_set",
            });
        }
        return Ok(Opened::Directory(bundle.to_path_buf()));
    }

    if bundle.is_file() {
        codepack_archive::ArchiveFormat::ensure_reopenable(bundle)
            .map_err(|error| CliError::message(error.to_string()))?;
        let directory = temp_dir()?;
        codepack_archive::extract_zip_safely(bundle, directory.path())
            .map_err(|error| CliError::message(error.to_string()))?;
        return Ok(Opened::Extracted {
            directory,
            kind: "zip",
        });
    }

    Err(CliError::message(format!(
        "{} is not a file or a directory",
        bundle.display()
    )))
}

fn temp_dir() -> Result<tempfile::TempDir> {
    tempfile::tempdir().map_err(|source| CliError::Read {
        path: PathBuf::from("(temporary directory)"),
        source,
    })
}

/// How deep a bundle's tree may be before this walk stops descending.
///
/// A bundle is untrusted input, and a single archive member named `a/a/…/a/f.txt` costs
/// almost nothing to send while creating an arbitrarily deep tree on disk.
/// `codepack_archive::ExtractLimits::max_depth` refuses such a member at extraction; this
/// is the same ceiling on the consuming side, because `verify` also accepts a bundle that
/// is already an ordinary directory.
///
/// 64 is past anything real: the deepest tree a bundle legitimately carries is a
/// dependency directory, and those are tens of levels.
pub(super) const MAX_BUNDLE_DEPTH: usize = 64;

/// The files of a bundle, relative to `root`, and whether the depth ceiling cut the walk
/// short.
///
/// Symlinks are not followed: a bundle is untrusted input, and a link pointing out of
/// the extracted tree would otherwise be read from wherever it aimed (invariant I7).
///
/// Truncation is returned rather than swallowed. A security check that quietly examined
/// less than the whole bundle, and then printed a clean verdict, is worse than one that
/// fails.
pub(super) fn collect_files(root: &Path) -> Result<(Vec<PathBuf>, bool)> {
    let mut files = Vec::new();
    let mut truncated = false;

    for entry in walkdir::WalkDir::new(root)
        .max_depth(MAX_BUNDLE_DEPTH)
        .follow_links(false)
        .sort_by_file_name()
    {
        let entry = entry.map_err(|error| CliError::Read {
            path: error.path().unwrap_or(root).to_path_buf(),
            source: error.into_io_error().unwrap_or_else(|| {
                std::io::Error::other("the bundle's directory tree could not be read")
            }),
        })?;

        // A directory sitting exactly at the ceiling is one this walk did not open.
        if entry.depth() == MAX_BUNDLE_DEPTH && entry.file_type().is_dir() {
            truncated = true;
            continue;
        }
        // `file_type` here is the entry's own type because links are not followed, so a
        // symlink is a symlink rather than whatever it aims at.
        if !entry.file_type().is_file() {
            continue;
        }
        if let Ok(relative) = entry.path().strip_prefix(root) {
            files.push(relative.to_path_buf());
        }
    }

    files.sort();
    Ok((files, truncated))
}
