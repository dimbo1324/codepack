//! macOS launch agents and daemons. Takes its directories as arguments so it can be
//! tested against a made-up tree. Apple's own `/System/Library` jobs are not listed.

use std::path::{Path, PathBuf};

use super::plist::parse_job;
use super::{AutostartEntry, SCOPE_MACHINE, SCOPE_USER, directory_entries, read_definition};
use crate::model::SystemError;

const SOURCE_LAUNCH_AGENT: &str = "launch_agent";
const SOURCE_LAUNCH_DAEMON: &str = "launch_daemon";
const PLIST_EXTENSION: &str = "plist";

#[derive(Debug, Clone)]
pub(crate) struct Directory {
    pub(crate) path: PathBuf,
    pub(crate) source: &'static str,
    pub(crate) scope: &'static str,
}

pub(crate) fn standard_directories(home: Option<&Path>) -> Vec<Directory> {
    let directory = |path: PathBuf, source, scope| Directory {
        path,
        source,
        scope,
    };
    let user = home.map(|home| {
        directory(
            home.join("Library/LaunchAgents"),
            SOURCE_LAUNCH_AGENT,
            SCOPE_USER,
        )
    });
    user.into_iter()
        .chain([
            directory(
                PathBuf::from("/Library/LaunchAgents"),
                SOURCE_LAUNCH_AGENT,
                SCOPE_MACHINE,
            ),
            directory(
                PathBuf::from("/Library/LaunchDaemons"),
                SOURCE_LAUNCH_DAEMON,
                SCOPE_MACHINE,
            ),
        ])
        .collect()
}

/// `enabled` is `Some(false)` when the definition disables itself and `None` otherwise:
/// `launchctl`'s override database, which has the final word, is not read.
pub(crate) fn list(directories: &[Directory]) -> Result<Vec<AutostartEntry>, SystemError> {
    let mut entries = Vec::new();
    for directory in directories {
        for path in directory_entries(&directory.path)? {
            if path.extension().is_none_or(|ext| ext != PLIST_EXTENSION) {
                continue;
            }
            let job = read_definition(&path).and_then(|content| parse_job(&content));
            let stem = path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default();
            entries.push(AutostartEntry {
                name: job
                    .as_ref()
                    .and_then(|job| job.label.clone())
                    .unwrap_or(stem),
                command: job
                    .as_ref()
                    .map(|job| job.command.clone())
                    .unwrap_or_default(),
                source: directory.source.to_owned(),
                scope: directory.scope.to_owned(),
                enabled: job.filter(|job| job.disabled).map(|_| false),
                location: path.display().to_string(),
            });
        }
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn plists_are_listed_even_when_they_cannot_be_parsed() {
        let root = tempfile::tempdir().unwrap();
        let write = |name: &str, content: &str| {
            fs::write(root.path().join(name), content).unwrap();
        };
        write(
            "a.plist",
            "<dict><key>Label</key><string>job.a</string><key>Program</key>\
             <string>/bin/a</string><key>Disabled</key><true/></dict>",
        );
        write("b.plist", "garbage");
        write("readme.txt", "not a job");
        let entries = list(&[Directory {
            path: root.path().to_path_buf(),
            source: SOURCE_LAUNCH_DAEMON,
            scope: SCOPE_MACHINE,
        }])
        .unwrap();
        let seen: Vec<_> = entries
            .iter()
            .map(|e| (e.name.as_str(), e.command.as_str(), e.enabled))
            .collect();
        assert_eq!(seen, [("job.a", "/bin/a", Some(false)), ("b", "", None)]);
        assert_eq!(entries[0].source, "launch_daemon");
    }

    #[test]
    fn the_standard_directories_cover_agents_and_daemons() {
        let directories = standard_directories(Some(Path::new("/Users/u")));
        let summary: Vec<_> = directories.iter().map(|d| (d.source, d.scope)).collect();
        assert_eq!(
            summary,
            [
                ("launch_agent", "user"),
                ("launch_agent", "machine"),
                ("launch_daemon", "machine"),
            ]
        );
        assert_eq!(standard_directories(None).len(), 2);
    }
}
