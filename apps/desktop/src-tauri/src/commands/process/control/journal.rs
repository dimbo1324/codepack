//! What homedeck has suspended, kept on disk so that a crash, a forced kill or a logoff
//! does not make it forget.
//!
//! The in-memory ledger is the working record; this file is its copy of the one part that
//! must outlive the process. It is rewritten whole, through a `.partial` file and a rename
//! (the pattern the archive writer uses), so a reader sees either the old content or the
//! new, never half of one.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use homedeck_core::time::UtcDateTime;
use serde::{Deserialize, Serialize};

pub const FILE_NAME: &str = "suspended.json";
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub pid: u32,
    /// With the pid, what tells this process from a later one that reuses the pid.
    pub started_at_ms: u64,
    pub name: String,
    /// `YYYY-MM-DDTHH:MM:SSZ`, derived from `suspended_at_unix_s`, which is what is read.
    pub suspended_at: String,
    pub suspended_at_unix_s: i64,
}

impl JournalEntry {
    pub fn new(pid: u32, started_at_ms: u64, name: &str, suspended_at_unix_s: i64) -> Self {
        Self {
            pid,
            started_at_ms,
            name: name.to_string(),
            suspended_at: UtcDateTime::from_unix_seconds(suspended_at_unix_s).format_iso8601_utc(),
            suspended_at_unix_s,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct JournalFile {
    schema_version: u32,
    entries: Vec<JournalEntry>,
}

/// What reading the journal found.
#[derive(Debug, PartialEq, Eq)]
pub enum Loaded {
    /// Nothing was recorded, or no file exists.
    Entries(Vec<JournalEntry>),
    /// The file could not be used. `set_aside` is where it was moved to, if it could be.
    Unreadable {
        reason: String,
        set_aside: Option<PathBuf>,
    },
}

#[derive(Debug, Clone)]
pub struct Journal {
    path: PathBuf,
}

impl Journal {
    pub fn in_dir(directory: &Path) -> Self {
        Self {
            path: directory.join(FILE_NAME),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn write(&self, entries: &[JournalEntry]) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let file = JournalFile {
            schema_version: SCHEMA_VERSION,
            entries: entries.to_vec(),
        };
        let mut json = serde_json::to_vec_pretty(&file).map_err(io::Error::other)?;
        json.push(b'\n');
        let staging = self.sibling(".partial");
        let written = File::create(&staging).and_then(|mut staged| {
            staged.write_all(&json)?;
            staged.sync_all()
        });
        match written.and_then(|()| fs::rename(&staging, &self.path)) {
            Ok(()) => Ok(()),
            Err(error) => {
                let _leftover = fs::remove_file(&staging);
                Err(error)
            }
        }
    }

    /// Reads the journal. A file that cannot be used is renamed rather than deleted, so
    /// that what it held can still be looked at, and the next write starts a clean one.
    pub fn read(&self) -> Loaded {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Loaded::Entries(Vec::new());
            }
            Err(error) => return self.unreadable(format!("it could not be read: {error}")),
        };
        match serde_json::from_slice::<JournalFile>(&bytes) {
            Ok(file) if file.schema_version == SCHEMA_VERSION => Loaded::Entries(file.entries),
            Ok(file) => self.unreadable(format!(
                "schema_version {} is not one this version reads ({SCHEMA_VERSION})",
                file.schema_version
            )),
            Err(error) => self.unreadable(format!("it is not valid: {error}")),
        }
    }

    fn unreadable(&self, reason: String) -> Loaded {
        let stamp = UtcDateTime::now().format_compact();
        let target = self.sibling(&format!(".unreadable-{stamp}"));
        let set_aside = fs::rename(&self.path, &target).ok().map(|()| target);
        Loaded::Unreadable { reason, set_aside }
    }

    fn sibling(&self, suffix: &str) -> PathBuf {
        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(suffix);
        self.path.with_file_name(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(pid: u32) -> JournalEntry {
        JournalEntry::new(pid, 1_000 + u64::from(pid), "worker", 1_764_410_000)
    }

    #[test]
    fn what_is_written_is_read_back() {
        let directory = tempfile::tempdir().unwrap();
        let journal = Journal::in_dir(directory.path());
        let entries = vec![entry(7), entry(9)];
        journal.write(&entries).unwrap();
        assert_eq!(journal.read(), Loaded::Entries(entries));
    }

    #[test]
    fn a_missing_file_is_an_empty_journal() {
        let directory = tempfile::tempdir().unwrap();
        let journal = Journal::in_dir(&directory.path().join("not-yet"));
        assert_eq!(journal.read(), Loaded::Entries(Vec::new()));
    }

    #[test]
    fn the_file_carries_its_version_and_a_moment_with_seconds_and_zone() {
        let directory = tempfile::tempdir().unwrap();
        let journal = Journal::in_dir(directory.path());
        journal.write(&[entry(7)]).unwrap();
        let text = fs::read_to_string(journal.path()).unwrap();
        assert!(text.contains("\"schema_version\": 1"), "{text}");
        assert!(text.contains("\"suspended_at\": \"2025-11-29T"), "{text}");
        assert!(text.contains("Z\""), "{text}");
    }

    #[test]
    fn a_write_leaves_no_staging_file_and_replaces_the_old_content() {
        let directory = tempfile::tempdir().unwrap();
        let journal = Journal::in_dir(directory.path());
        journal.write(&[entry(7)]).unwrap();
        journal.write(&[]).unwrap();
        assert_eq!(journal.read(), Loaded::Entries(Vec::new()));
        let names: Vec<_> = fs::read_dir(directory.path())
            .unwrap()
            .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, [FILE_NAME]);
    }

    #[test]
    fn garbage_and_other_versions_are_set_aside_not_deleted() {
        for content in [
            "{ not json".to_string(),
            r#"{"schema_version": 99, "entries": []}"#.to_string(),
            r#"{"entries": []}"#.to_string(),
        ] {
            let directory = tempfile::tempdir().unwrap();
            let journal = Journal::in_dir(directory.path());
            fs::write(journal.path(), &content).unwrap();

            let Loaded::Unreadable { set_aside, .. } = journal.read() else {
                panic!("{content} must not be read");
            };
            let kept = set_aside.expect("the file is renamed");
            assert_eq!(fs::read_to_string(kept).unwrap(), content);
            assert!(!journal.path().exists());
            assert_eq!(journal.read(), Loaded::Entries(Vec::new()));
        }
    }
}
