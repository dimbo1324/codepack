use std::fs;
use std::path::{Path, PathBuf};

use super::{Ctx, secret};

impl Ctx<'_> {
    /// Looks through the files an external tool wrote into `directory`: one that holds
    /// credentials is moved to `SECRETS/<secret_sub>/` when secrets are included and
    /// deleted otherwise, so it never sits in the readable part of the result folder.
    pub(crate) fn triage_dir(&mut self, directory: &Path, secret_sub: &str) {
        let entries: Vec<PathBuf> = fs::read_dir(directory)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_file())
            .collect();
        for path in entries {
            let Ok(bytes) = fs::read(&path) else {
                continue;
            };
            if !secret::holds_credentials(&path, &String::from_utf8_lossy(&bytes)) {
                self.written.push(path);
                continue;
            }
            let name = path
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            let target = self.secret_path(&format!("{secret_sub}/{name}"));
            let moved = target
                .as_ref()
                .is_some_and(|target| fs::rename(&path, target).is_ok());
            match target {
                Some(target) if moved => {
                    self.adopt_secret(&target);
                    self.note(&format!(
                        "{name} holds credentials: saved in SECRETS/{secret_sub}/"
                    ));
                }
                _ => {
                    let _ = fs::remove_file(&path);
                    self.note(&format!("{name} holds credentials and was withheld"));
                }
            }
        }
    }
}
