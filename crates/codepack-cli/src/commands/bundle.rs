//! Making an exported bundle available as a directory, for the commands that work on
//! one after the fact: `handoff`, `ask` and `verify` must agree on what counts as a
//! bundle, so the classification and unpacking live here once.

use std::path::{Path, PathBuf};

use crate::error::{CliError, Result};

/// What a bundle path turned out to be. Decided by looking, not by a flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BundleKind {
    /// An already-extracted bundle folder.
    Directory,
    /// A split set, recognised by its manifest.
    ArchiveSet,
    /// A single archive, already checked to be one this build can reopen.
    Zip,
}

impl BundleKind {
    pub(crate) fn of(bundle: &Path) -> Result<Self> {
        if bundle.is_dir() {
            // An archive set is a directory too, so the manifest is what tells them apart.
            if bundle
                .join(codepack_archive::ARCHIVE_SET_MANIFEST_FILE_NAME)
                .is_file()
            {
                return Ok(Self::ArchiveSet);
            }
            return Ok(Self::Directory);
        }
        if bundle.is_file() {
            codepack_archive::ArchiveFormat::ensure_reopenable(bundle)
                .map_err(|error| CliError::message(error.to_string()))?;
            return Ok(Self::Zip);
        }
        Err(CliError::message(format!(
            "{} is not a file or a directory",
            bundle.display()
        )))
    }

    /// The label `verify` reports as `bundle_kind`.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Directory => "directory",
            Self::ArchiveSet => "archive_set",
            Self::Zip => "zip",
        }
    }
}

/// Unpacks an archive-shaped bundle into `destination`, through the traversal-checked
/// extractors (invariant I7): a bundle can have come from somewhere else. A
/// [`BundleKind::Directory`] has nothing to unpack.
pub(crate) fn unpack(bundle: &Path, kind: BundleKind, destination: &Path) -> Result<()> {
    let unpacked = match kind {
        BundleKind::Directory => return Ok(()),
        BundleKind::ArchiveSet => codepack_archive::restore_archive_set(bundle, destination),
        BundleKind::Zip => codepack_archive::extract_zip_safely(bundle, destination),
    };
    unpacked
        .map(drop)
        .map_err(|error| CliError::message(error.to_string()))
}

#[derive(Debug)]
pub(crate) struct OpenedBundle {
    pub directory: PathBuf,
    pub extracted: bool,
}

/// Makes the bundle's content available as a directory that outlives this process.
///
/// Deliberately unlike `verify`, which unpacks into a temporary directory and throws it
/// away: there, the answer is the report; here, the directory outlives the command —
/// `handoff`'s agent has to open it afterwards, and `ask`'s answer is written into it.
pub(crate) fn open_bundle(bundle: &Path) -> Result<OpenedBundle> {
    let kind = BundleKind::of(bundle)?;
    let destination = match kind {
        BundleKind::Directory => {
            return Ok(OpenedBundle {
                directory: bundle.to_path_buf(),
                extracted: false,
            });
        }
        BundleKind::ArchiveSet => bundle.join("_extracted"),
        BundleKind::Zip => {
            let parent = bundle.parent().ok_or_else(|| {
                CliError::message(format!("{} has no parent directory", bundle.display()))
            })?;
            let stem = bundle
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_else(|| "bundle".to_string());
            parent.join(format!("{stem}_extracted"))
        }
    };
    unpack(bundle, kind, &destination)?;
    Ok(OpenedBundle {
        directory: destination,
        extracted: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_extracted_bundle_directory_is_used_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let opened = open_bundle(dir.path()).unwrap();
        assert_eq!(opened.directory, dir.path());
        assert!(!opened.extracted);
    }

    #[test]
    fn a_missing_bundle_is_named_in_the_error() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("nope.zip");
        let error = open_bundle(&missing).unwrap_err().to_string();
        assert!(error.contains("nope.zip"), "{error}");
    }

    #[test]
    fn an_archive_is_unpacked_beside_itself_so_it_outlives_this_process() {
        // The whole reason this does not reuse `verify`'s temporary directory.
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("bundle.zip");
        let file = std::fs::File::create(&archive).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        writer
            .start_file::<_, ()>("AI_CONTEXT/00.md", zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut writer, b"overview\n").unwrap();
        writer.finish().unwrap();

        let opened = open_bundle(&archive).unwrap();
        assert!(opened.extracted);
        assert_eq!(opened.directory, dir.path().join("bundle_extracted"));
        assert!(opened.directory.join("AI_CONTEXT").join("00.md").is_file());
    }
}
