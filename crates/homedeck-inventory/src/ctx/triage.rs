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
            let name = path
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            let Ok(bytes) = fs::read(&path) else {
                self.withhold(
                    &path,
                    &format!("{name} could not be read to check it for credentials"),
                );
                continue;
            };
            if !secret::holds_credentials(&path, &String::from_utf8_lossy(&bytes)) {
                self.written.push(path);
                continue;
            }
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
                _ => self.withhold(&path, &format!("{name} holds credentials and was withheld")),
            }
        }
    }

    /// Takes a file out of the readable part of the result folder. When even that fails,
    /// the file is emptied, and if that fails too the section says the file is still
    /// there: it is never left silently readable.
    fn withhold(&mut self, path: &Path, message: &str) {
        if fs::remove_file(path).is_ok() || fs::write(path, b"").is_ok() {
            self.note(message);
        } else {
            self.fail_step(&format!(
                "{message}, and it could not be removed: delete {} by hand before sharing this folder",
                path.display()
            ));
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use std::os::windows::fs::OpenOptionsExt;
    use std::time::Duration;

    use crate::ctx::Env;
    use crate::ctx::tests::Fixture;
    use crate::os::Os;

    use super::*;

    fn run_triage(held_share_mode: u32, content: &str) -> Vec<String> {
        let fixture = Fixture::new(false);
        let env = Env {
            os: Os::current(),
            elevated: false,
            runner: &crate::exec::SystemRunner,
            layout: &fixture.layout,
            options: &fixture.options,
        };
        let mut ctx = Ctx::new(&env, &fixture.cancel, Duration::from_secs(20));
        let directory = ctx.backup_dir("tasks").unwrap();
        let file = directory.join("held.xml");
        fs::write(&file, content).unwrap();
        let _hold = fs::OpenOptions::new()
            .read(true)
            .share_mode(held_share_mode)
            .open(&file)
            .unwrap();
        ctx.triage_dir(&directory, "tasks");
        ctx.harvest().problems
    }

    #[test]
    fn a_credential_file_that_cannot_be_removed_is_reported() {
        let problems = run_triage(1, "<Task>password=hunter2hunter2xyz</Task>");
        assert!(
            problems.iter().any(|p| p.contains("held.xml")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_file_that_cannot_be_read_is_reported() {
        let problems = run_triage(0, "<Task/>");
        assert!(
            problems.iter().any(|p| p.contains("held.xml")),
            "{problems:?}"
        );
    }
}
