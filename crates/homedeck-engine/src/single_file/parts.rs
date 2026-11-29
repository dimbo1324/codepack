//! The files a single-file export writes. Every part is staged beside its destination
//! as `.partial`; none takes its real name until all of them are complete, and a rename
//! that fails puts back what was there before.

use std::ffi::OsString;
use std::fs;
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::error::{EngineError, Result};

use super::compose::Sink;

const STAGING_SUFFIX: &str = ".partial";
/// Where an earlier file waits until every new one is in place.
const BACKUP_SUFFIX: &str = ".previous.partial";

pub(super) struct PartFiles {
    output: PathBuf,
    staged: Vec<PathBuf>,
    current: Option<BufWriter<fs::File>>,
}

/// `<stem>.part<N>.<ext>` beside `output`.
pub(super) fn part_path(output: &Path, number: usize) -> PathBuf {
    let mut name = output.file_stem().map(OsString::from).unwrap_or_default();
    name.push(format!(".part{number}"));
    if let Some(extension) = output.extension() {
        name.push(".");
        name.push(extension);
    }
    output.with_file_name(name)
}

fn suffixed(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().map(OsString::from).unwrap_or_default();
    name.push(suffix);
    path.with_file_name(name)
}

impl PartFiles {
    pub(super) fn new(output: &Path) -> Result<Self> {
        if output.is_dir() {
            return Err(io_error(
                output,
                std::io::Error::new(ErrorKind::InvalidInput, "the output is a folder"),
            ));
        }
        if let Some(parent) = output.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|source| io_error(parent, source))?;
        }
        Ok(Self {
            output: output.to_path_buf(),
            staged: Vec::new(),
            current: None,
        })
    }

    fn close_current(&mut self) -> Result<()> {
        if let Some(mut writer) = self.current.take() {
            let path = self.staged.last().unwrap_or(&self.output);
            writer.flush().map_err(|source| io_error(path, source))?;
        }
        Ok(())
    }

    /// Gives every staged part its final name — the requested one when there is a
    /// single part — and returns those names in part order.
    pub(super) fn commit(mut self) -> Result<Vec<PathBuf>> {
        self.close_current()?;
        let single = self.staged.len() == 1;
        let targets: Vec<PathBuf> = (1..=self.staged.len())
            .map(|number| {
                if single {
                    self.output.clone()
                } else {
                    part_path(&self.output, number)
                }
            })
            .collect();

        let mut replaced: Vec<(&PathBuf, Option<PathBuf>)> = Vec::new();
        let mut failure = None;
        for (staged, target) in self.staged.iter().zip(&targets) {
            match replace(staged, target) {
                Ok(backup) => replaced.push((target, backup)),
                Err(error) => {
                    failure = Some(io_error(target, error));
                    break;
                }
            }
        }
        if let Some(error) = failure {
            for (target, backup) in replaced.into_iter().rev() {
                // Nothing can be reported over the failure that is already being
                // returned, so putting things back is best effort.
                let _ = fs::remove_file(target);
                if let Some(backup) = backup {
                    let _ = fs::rename(backup, target);
                }
            }
            return Err(error);
        }
        for backup in replaced.into_iter().filter_map(|(_, backup)| backup) {
            let _ = fs::remove_file(backup);
        }
        self.staged.clear();
        Ok(targets)
    }
}

/// Moves `staged` to `target`, setting aside a file already there and returning where.
fn replace(staged: &Path, target: &Path) -> std::io::Result<Option<PathBuf>> {
    let backup = match fs::symlink_metadata(target) {
        Ok(metadata) if metadata.is_dir() => {
            return Err(std::io::Error::new(
                ErrorKind::AlreadyExists,
                "a folder has the name of an output file",
            ));
        }
        Ok(_) => {
            let backup = suffixed(target, BACKUP_SUFFIX);
            fs::rename(target, &backup)?;
            Some(backup)
        }
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    if let Err(error) = fs::rename(staged, target) {
        if let Some(backup) = &backup {
            let _ = fs::rename(backup, target);
        }
        return Err(error);
    }
    Ok(backup)
}

impl Sink for PartFiles {
    fn start_part(&mut self) -> Result<()> {
        self.close_current()?;
        let staged = suffixed(
            &part_path(&self.output, self.staged.len() + 1),
            STAGING_SUFFIX,
        );
        // Removed and created anew: opening what is there would follow a link left
        // under this name, possibly into the project (invariant I2).
        match fs::remove_file(&staged) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                return Err(io_error(&staged, error));
            }
            _ => {}
        }
        let file = fs::File::create_new(&staged).map_err(|source| io_error(&staged, source))?;
        self.staged.push(staged);
        self.current = Some(BufWriter::new(file));
        Ok(())
    }

    fn write(&mut self, text: &str) -> Result<()> {
        let path = self.staged.last().unwrap_or(&self.output);
        let Some(writer) = &mut self.current else {
            return Err(io_error(path, std::io::Error::other("no part is open")));
        };
        writer
            .write_all(text.as_bytes())
            .map_err(|source| io_error(path, source))
    }
}

/// A run that ends without committing, for whatever reason, leaves no staged file.
impl Drop for PartFiles {
    fn drop(&mut self) {
        self.current = None;
        for staged in &self.staged {
            let _ = fs::remove_file(staged);
        }
    }
}

/// Files of an earlier export that now sit beside this one and could be taken for part
/// of it. They are reported, never deleted.
pub(super) fn leftovers(output: &Path, written: usize) -> Vec<PathBuf> {
    let split = written > 1;
    let first_unused = if split { written + 1 } else { 1 };
    let earlier_parts = (first_unused..)
        .map(|number| part_path(output, number))
        .take_while(|path| path.is_file());
    let earlier_whole = (split && output.is_file()).then(|| output.to_path_buf());
    earlier_whole.into_iter().chain(earlier_parts).collect()
}

pub(super) fn io_error(path: &Path, source: std::io::Error) -> EngineError {
    EngineError::Io {
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn staged(output: &Path, contents: &[&str]) -> PartFiles {
        let mut files = PartFiles::new(output).unwrap();
        for content in contents {
            files.start_part().unwrap();
            files.write(content).unwrap();
        }
        files
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn part_names_keep_the_stem_and_the_extension() {
        assert_eq!(
            part_path(Path::new("/o/my.app.md"), 2),
            Path::new("/o/my.app.part2.md")
        );
        assert_eq!(
            part_path(Path::new("/o/notes"), 1),
            Path::new("/o/notes.part1")
        );
    }

    #[test]
    fn nothing_takes_its_name_before_commit_and_dropping_removes_the_staging() {
        let dir = tempfile::tempdir().unwrap();
        let files = staged(&dir.path().join("o.md"), &["a", "b"]);
        assert_eq!(
            names(dir.path()),
            ["o.part1.md.partial", "o.part2.md.partial"]
        );
        drop(files);
        assert!(names(dir.path()).is_empty());
    }

    #[test]
    fn one_part_takes_the_requested_name_and_replaces_the_earlier_file() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("o.md");
        fs::write(&output, "earlier").unwrap();

        let written = staged(&output, &["new"]).commit().unwrap();

        assert_eq!(written, std::slice::from_ref(&output));
        assert_eq!(fs::read_to_string(&output).unwrap(), "new");
        assert_eq!(names(dir.path()), ["o.md"]);
    }

    /// A folder standing where the second part should go: the first part has already
    /// been renamed by then and has to be taken back.
    #[test]
    fn a_failed_rename_restores_every_earlier_file() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("o.md");
        fs::write(part_path(&output, 1), "earlier one").unwrap();
        fs::create_dir(part_path(&output, 2)).unwrap();

        let error = staged(&output, &["new one", "new two", "new three"])
            .commit()
            .unwrap_err();

        assert!(matches!(error, EngineError::Io { .. }), "{error:?}");
        assert_eq!(
            fs::read_to_string(part_path(&output, 1)).unwrap(),
            "earlier one"
        );
        assert_eq!(names(dir.path()), ["o.part1.md", "o.part2.md"]);
    }

    #[test]
    fn leftovers_of_an_earlier_export_are_found() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("o.md");
        for path in [
            output.clone(),
            part_path(&output, 1),
            part_path(&output, 2),
            part_path(&output, 3),
        ] {
            fs::write(path, "x").unwrap();
        }

        assert_eq!(
            leftovers(&output, 2),
            [output.clone(), part_path(&output, 3)]
        );
        assert_eq!(leftovers(&output, 1).len(), 3);
    }
}
