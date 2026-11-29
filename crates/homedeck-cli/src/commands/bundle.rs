//! Making an exported bundle available as a directory, for the commands that work on
//! one after the fact: `handoff`, `ask` and `verify` must agree on what counts as a
//! bundle, so the classification and unpacking live here once.

use std::path::{Path, PathBuf};

use homedeck_archive::ArchiveFormat;
use homedeck_core::CancellationToken;

use crate::error::{CliError, Result};

/// What a bundle path turned out to be. Decided by looking, not by a flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BundleKind {
    /// An already-extracted bundle folder.
    Directory,
    /// A split set, recognised by its manifest.
    ArchiveSet,
    /// A single `.zip`, or a file whose extension names no other container.
    Zip,
    SevenZip,
    /// Reading it needs an installed RAR tool, checked before anything is created.
    Rar,
}

impl BundleKind {
    pub(crate) fn of(bundle: &Path) -> Result<Self> {
        if bundle.is_dir() {
            // An archive set is a directory too, so the manifest is what tells them apart.
            if bundle
                .join(homedeck_archive::ARCHIVE_SET_MANIFEST_FILE_NAME)
                .is_file()
            {
                return Ok(Self::ArchiveSet);
            }
            return Ok(Self::Directory);
        }
        if bundle.is_file() {
            ArchiveFormat::ensure_readable(bundle).map_err(CliError::from_display)?;
            return Ok(match ArchiveFormat::from_path(bundle) {
                Some(ArchiveFormat::SevenZip) => Self::SevenZip,
                Some(ArchiveFormat::Rar) => Self::Rar,
                Some(ArchiveFormat::Zip) | None => Self::Zip,
            });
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
            Self::SevenZip => "7z",
            Self::Rar => "rar",
        }
    }
}

/// Unpacks an archive-shaped bundle into `destination`, through the traversal-checked
/// extractor (invariant I7): a bundle can have come from somewhere else. A
/// [`BundleKind::Directory`] has nothing to unpack.
pub(crate) fn unpack(bundle: &Path, kind: BundleKind, destination: &Path) -> Result<()> {
    if kind == BundleKind::Directory {
        return Ok(());
    }
    homedeck_archive::extract_bundle(bundle, destination, &CancellationToken::new())
        .map(drop)
        .map_err(CliError::from_display)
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
        BundleKind::Zip | BundleKind::SevenZip | BundleKind::Rar => {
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
    fn the_container_is_recognised_by_its_extension() {
        let dir = tempfile::tempdir().unwrap();
        for (name, kind) in [
            ("bundle.zip", BundleKind::Zip),
            ("bundle.7z", BundleKind::SevenZip),
            ("bundle", BundleKind::Zip),
        ] {
            let path = dir.path().join(name);
            std::fs::write(&path, b"x").unwrap();
            assert_eq!(BundleKind::of(&path).unwrap(), kind, "{name}");
        }
    }

    #[test]
    fn a_7z_bundle_is_unpacked_beside_itself_too() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source");
        std::fs::create_dir_all(source.join("AI_CONTEXT")).unwrap();
        std::fs::write(source.join("AI_CONTEXT/00.md"), "overview\n").unwrap();
        let archive = dir.path().join("bundle.7z");
        homedeck_archive::pack_files(
            &source,
            &[PathBuf::from("AI_CONTEXT/00.md")],
            &archive,
            ArchiveFormat::SevenZip,
            &CancellationToken::new(),
        )
        .unwrap();

        let opened = open_bundle(&archive).unwrap();

        assert!(opened.extracted);
        assert_eq!(opened.directory, dir.path().join("bundle_extracted"));
        assert!(opened.directory.join("AI_CONTEXT").join("00.md").is_file());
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
