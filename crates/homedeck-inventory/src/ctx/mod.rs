//! What a collector sees: a place to put report text, run commands under the section's
//! time budget, and write into the result folder. It is the only way anything reaches
//! disk, which is what makes "a secret appears only in `SECRETS/`" checkable.

mod copy;
mod secret;
mod steps;
#[cfg(test)]
pub(crate) mod tests;
mod triage;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use homedeck_core::CancellationToken;

use crate::error::SectionError;
use crate::exec::{CommandOutput, CommandRunner, CommandSpec, Outcome, powershell, resolve};
use crate::layout::Layout;
use crate::options::InventoryOptions;
use crate::os::Os;
use crate::safety::{safe_name, scrub};

pub(crate) use copy::{CopyOutcome, is_link};
pub(crate) use secret::Secret;
pub(crate) use steps::Step;

const STDERR_SHOWN_CHARS: usize = 600;

/// What every section of one run shares.
pub(crate) struct Env<'a> {
    pub os: Os,
    pub elevated: bool,
    pub runner: &'a dyn CommandRunner,
    pub layout: &'a Layout,
    pub options: &'a InventoryOptions,
}

pub(crate) struct Ctx<'a> {
    env: &'a Env<'a>,
    cancel: &'a CancellationToken,
    deadline: Instant,
    budget: Duration,
    text: String,
    written: Vec<PathBuf>,
    secret_files: Vec<PathBuf>,
    combined: Vec<PathBuf>,
    copy_remaining: u64,
    ok_steps: usize,
    problems: Vec<String>,
}

/// What a section leaves behind when it ends.
pub(crate) struct Harvest {
    pub text: String,
    pub artifacts: Vec<PathBuf>,
    pub secret_files: Vec<PathBuf>,
    pub combined: Vec<PathBuf>,
    pub ok_steps: usize,
    pub problems: Vec<String>,
}

impl<'a> Ctx<'a> {
    pub(crate) fn new(env: &'a Env<'a>, cancel: &'a CancellationToken, budget: Duration) -> Self {
        Self {
            env,
            cancel,
            deadline: Instant::now() + budget,
            budget,
            text: String::new(),
            written: Vec::new(),
            secret_files: Vec::new(),
            combined: Vec::new(),
            copy_remaining: env.options.max_section_copy_bytes,
            ok_steps: 0,
            problems: Vec::new(),
        }
    }

    pub(crate) fn harvest(self) -> Harvest {
        Harvest {
            text: self.text,
            artifacts: self.written,
            secret_files: self.secret_files,
            combined: self.combined,
            ok_steps: self.ok_steps,
            problems: self.problems,
        }
    }

    pub(crate) fn os(&self) -> Os {
        self.env.os
    }

    pub(crate) fn elevated(&self) -> bool {
        self.env.elevated
    }

    /// The result folder: in-process walkers skip it.
    pub(crate) fn result_root(&self) -> &Path {
        self.env.layout.root()
    }

    pub(crate) fn cancel_token(&self) -> &CancellationToken {
        self.cancel
    }

    /// Stops a section that was cancelled or has used its time budget.
    pub(crate) fn check(&self) -> Result<(), SectionError> {
        if self.cancel.is_cancelled() {
            Err(SectionError::Cancelled)
        } else if Instant::now() >= self.deadline {
            Err(SectionError::TimedOut)
        } else {
            Ok(())
        }
    }

    pub(crate) fn max_file_bytes(&self) -> u64 {
        self.env.options.max_file_bytes
    }

    pub(crate) fn deadline(&self) -> Instant {
        self.deadline
    }

    pub(crate) fn should_stop(&self) -> bool {
        self.check().is_err()
    }

    // ---- report text ---------------------------------------------------------------

    /// Adds a line. Passes through [`scrub`], so a credential-shaped value is removed
    /// whatever produced it.
    pub(crate) fn line(&mut self, text: &str) {
        self.text.push_str(&scrub(text));
        self.text.push('\n');
    }

    pub(crate) fn blank(&mut self) {
        self.text.push('\n');
    }

    pub(crate) fn heading(&mut self, label: &str) {
        if !self.text.is_empty() && !self.text.ends_with("\n\n") {
            self.text.push('\n');
        }
        self.text.push_str(&format!("--- {} ---\n", scrub(label)));
    }

    /// A fact the reader should see in the report, such as how to restore something.
    pub(crate) fn note(&mut self, text: &str) {
        self.line(&format!("({text})"));
    }

    /// For a collector that does its work in this process: something worked.
    pub(crate) fn ok_step(&mut self) {
        self.ok_steps += 1;
    }

    /// For a collector that does its work in this process: something did not, and the
    /// section says so. `what` must not carry a secret.
    pub(crate) fn fail_step(&mut self, what: &str) {
        self.problems.push(what.to_string());
    }

    // ---- commands ------------------------------------------------------------------

    pub(crate) fn tool(&self, name: &str) -> Option<PathBuf> {
        resolve(name)
    }

    pub(crate) fn has_tool(&self, name: &str) -> bool {
        self.tool(name).is_some()
    }

    /// Runs one command inside the section's remaining time. The output is returned and
    /// not shown; use [`Self::show`] for that.
    pub(crate) fn run(&mut self, spec: &CommandSpec) -> CommandOutput {
        if self.cancel.is_cancelled() {
            return CommandOutput::failed(Outcome::Cancelled);
        }
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return CommandOutput::failed(Outcome::TimedOut);
        }
        let output = if spec.cwd.is_some() {
            self.env.runner.run(spec, remaining, self.cancel)
        } else {
            let mut placed = spec.clone();
            placed.cwd = neutral_cwd(self.env.layout.root(), &std::env::temp_dir());
            self.env.runner.run(&placed, remaining, self.cancel)
        };
        match &output.outcome {
            Outcome::NotFound | Outcome::Cancelled => {}
            Outcome::TimedOut => self.problems.push(format!("{}: timed out", spec.display())),
            Outcome::SpawnFailed(why) => self
                .problems
                .push(format!("{}: could not start ({why})", spec.display())),
            Outcome::Exited(_) if output.usable() => self.ok_steps += 1,
            Outcome::Exited(code) => self
                .problems
                .push(format!("{}: exit code {code}", spec.display())),
        }
        output
    }

    /// Runs a command and puts what it printed into the report under `label`. Returns
    /// whether it gave a usable answer.
    pub(crate) fn show(&mut self, label: &str, spec: &CommandSpec) -> bool {
        let output = self.run(spec);
        if !label.is_empty() {
            self.heading(label);
        }
        match &output.outcome {
            Outcome::NotFound => {
                self.note(&format!(
                    "not available: {} is not installed or not on PATH",
                    spec.program
                ));
                return false;
            }
            Outcome::TimedOut => {
                self.note(&format!(
                    "timed out after {} s",
                    self.budget.as_secs().max(1)
                ));
                return false;
            }
            Outcome::Cancelled => {
                self.note("cancelled");
                return false;
            }
            Outcome::SpawnFailed(why) => {
                self.note(&format!("could not start: {why}"));
                return false;
            }
            Outcome::Exited(_) => {}
        }
        let stdout = output.stdout.trim_end();
        if stdout.is_empty() {
            self.note("no output");
        } else {
            self.line(stdout);
        }
        if let Outcome::Exited(code) = output.outcome
            && code != 0
        {
            self.note(&format!("exit code {code}"));
        }
        let stderr = output.stderr.trim();
        if !stderr.is_empty() {
            let shown: String = stderr.chars().take(STDERR_SHOWN_CHARS).collect();
            self.line(&format!("[stderr] {shown}"));
        }
        if output.truncated {
            self.note("output was cut at its size limit");
        }
        output.usable()
    }

    /// A Windows PowerShell script, shown under `label`.
    pub(crate) fn ps(&mut self, label: &str, script: &str) -> bool {
        self.show(label, &powershell(script))
    }

    /// A Windows PowerShell script whose output is wanted as data, not shown.
    pub(crate) fn ps_data(&mut self, script: &str) -> Option<String> {
        let output = self.run(&powershell(script));
        output.usable().then_some(output.stdout)
    }

    /// A command's output as data, not shown. `None` when it is missing or failed.
    pub(crate) fn cmd_data(&mut self, program: &str, args: &[&str]) -> Option<String> {
        let output = self.run(&CommandSpec::new(program, args));
        output.usable().then_some(output.stdout)
    }

    // ---- the result folder ---------------------------------------------------------

    fn make_dir(&mut self, directory: &Path) -> bool {
        match fs::create_dir_all(directory) {
            Ok(()) => true,
            Err(error) => {
                self.problems
                    .push(format!("cannot create a folder ({})", error.kind()));
                false
            }
        }
    }

    /// `backup/<category>`, created.
    pub(crate) fn backup_dir(&mut self, category: &str) -> Option<PathBuf> {
        let directory = self.env.layout.backup(category);
        self.make_dir(&directory).then_some(directory)
    }

    /// `diagnostics/<name>`, its folder created; the file itself is the caller's to write.
    pub(crate) fn diagnostics_path(&mut self, name: &str) -> Option<PathBuf> {
        let directory = self.env.layout.diagnostics();
        self.make_dir(&directory)
            .then(|| directory.join(safe_name(name)))
    }

    /// `backup/<category>/<name>`, its folder created; the file itself is the caller's to
    /// write, then [`Self::adopt`].
    pub(crate) fn backup_path(&mut self, category: &str, name: &str) -> Option<PathBuf> {
        self.backup_dir(category)
            .map(|directory| directory.join(safe_name(name)))
    }

    pub(crate) fn write_backup(&mut self, category: &str, name: &str, bytes: &[u8]) -> bool {
        let Some(path) = self.backup_path(category, name) else {
            return false;
        };
        match fs::write(&path, bytes) {
            Ok(()) => {
                self.written.push(path);
                true
            }
            Err(error) => {
                self.problems
                    .push(format!("cannot write {name} ({})", error.kind()));
                false
            }
        }
    }

    /// Like [`Self::write_backup`], and the file is also folded into the combined report.
    pub(crate) fn write_data_file(&mut self, category: &str, name: &str, text: &str) -> bool {
        let masked = crate::safety::mask_url_credentials(text);
        let wrote = self.write_backup(category, name, masked.as_bytes());
        if wrote && let Some(path) = self.written.last().cloned() {
            self.combined.push(path);
        }
        wrote
    }

    /// Takes in the file a command was asked to write. A command that exited cleanly
    /// without writing it, or that left it empty, did not do its job: the section records
    /// that as a problem, so it cannot end as plain `ok`.
    pub(crate) fn expect_file(&mut self, file: &Path, what: &str) -> bool {
        if fs::metadata(file).is_ok_and(|m| m.is_file() && m.len() > 0) {
            self.adopt(file);
            true
        } else {
            if fs::metadata(file).is_ok_and(|m| m.is_file()) {
                // Only an empty file reaches here; removing it is tidiness, not a safeguard.
                let _ = fs::remove_file(file);
            }
            self.fail_step(&format!("{what}: the expected file was not created"));
            false
        }
    }

    /// Takes in a file or folder an external tool wrote, so the report lists it.
    pub(crate) fn adopt(&mut self, path: &Path) {
        let Ok(metadata) = fs::symlink_metadata(path) else {
            return;
        };
        if metadata.is_file() {
            self.written.push(path.to_path_buf());
        } else if metadata.is_dir() && !is_link(&metadata) {
            for entry in walkdir::WalkDir::new(path)
                .follow_links(false)
                .into_iter()
                .flatten()
            {
                if entry.file_type().is_file() {
                    self.written.push(entry.into_path());
                }
            }
        }
    }

    /// Copies a file into `backup/<category>`. The outcome goes into the report.
    pub(crate) fn copy_file_to(
        &mut self,
        category: &str,
        source: &Path,
        name: Option<&str>,
    ) -> CopyOutcome {
        let file_name = name.map_or_else(
            || {
                source
                    .file_name()
                    .map_or_else(|| "file".to_string(), |n| n.to_string_lossy().into_owned())
            },
            str::to_string,
        );
        let Some(destination) = self.backup_path(category, &file_name) else {
            return CopyOutcome::Failed("no folder".to_string());
        };
        let mut budget = self.copy_budget();
        let outcome = copy::copy_file(source, &destination, &mut budget);
        self.copy_remaining = budget.remaining;
        if matches!(outcome, CopyOutcome::Copied(_)) {
            self.written.push(destination);
        }
        self.line(&format!(
            "  {}: {}",
            source.display(),
            copy::describe(&outcome)
        ));
        outcome
    }

    /// Copies a folder's files into `backup/<category>/<name>`, links skipped.
    pub(crate) fn copy_tree_to(&mut self, category: &str, source: &Path, name: &str) -> u64 {
        let Some(base) = self.backup_dir(category) else {
            return 0;
        };
        let destination = base.join(safe_name(name));
        let mut budget = self.copy_budget();
        let cancel = self.cancel.clone();
        let deadline = self.deadline;
        let (bytes, problems) = copy::copy_tree(source, &destination, &mut budget, &|| {
            cancel.is_cancelled() || Instant::now() >= deadline
        });
        self.copy_remaining = budget.remaining;
        self.adopt(&destination);
        self.line(&format!(
            "  {}: copied {bytes} bytes, {} item(s) not copied",
            source.display(),
            problems.len()
        ));
        for (path, outcome) in problems.iter().take(10) {
            self.line(&format!(
                "    {}: {}",
                path.display(),
                copy::describe(outcome)
            ));
        }
        bytes
    }

    fn copy_budget(&self) -> copy::CopyBudget {
        copy::CopyBudget {
            max_file_bytes: self.env.options.max_file_bytes,
            remaining: self.copy_remaining,
        }
    }

    // ---- secrets -------------------------------------------------------------------

    /// Whether this run may read and keep secrets. A collector asks before reading one.
    pub(crate) fn wants_secrets(&self) -> bool {
        self.env.options.include_secrets
    }

    /// Writes `SECRETS/<name>` and says so in the report, by name only. Without the
    /// option the secret is dropped on the spot, and the report says it was withheld.
    pub(crate) fn secret_file(&mut self, name: &str, what: &str, secret: &Secret) -> bool {
        if !self.wants_secrets() {
            self.note(&format!(
                "{what} withheld: secrets are not included in this run"
            ));
            return false;
        }
        let Some(path) = self.secret_path(name) else {
            return false;
        };
        match secret::write_new_or_append(&path, secret) {
            Ok(()) => {
                if !self.secret_files.contains(&path) {
                    self.secret_files.push(path);
                }
                self.note(&format!("{what} saved separately: SECRETS/{name}"));
                true
            }
            Err(error) => {
                self.problems
                    .push(format!("cannot write SECRETS/{name} ({})", error.kind()));
                false
            }
        }
    }

    /// A path below `SECRETS/` whose folder exists and is private to this user. `None`
    /// when secrets are not included.
    pub(crate) fn secret_path(&mut self, name: &str) -> Option<PathBuf> {
        if !self.wants_secrets() {
            return None;
        }
        let mut path = self.env.layout.secrets();
        for part in name.split('/') {
            path.push(safe_name(part));
        }
        let directory = path.parent()?.to_path_buf();
        if !self.make_dir(&directory) {
            return None;
        }
        secret::make_private(&self.env.layout.secrets());
        Some(path)
    }

    /// Takes in a file an external tool wrote below `SECRETS/`.
    pub(crate) fn adopt_secret(&mut self, path: &Path) {
        if self.env.layout.is_inside_secrets(path) && path.is_file() {
            secret::make_private(path);
            if !self.secret_files.contains(&path.to_path_buf()) {
                self.secret_files.push(path.to_path_buf());
            }
        }
    }

    /// Copies a configuration file into `backup/<category>` unless it holds credentials:
    /// then it goes to `SECRETS/configs/` when secrets are included, and nowhere
    /// otherwise.
    pub(crate) fn copy_config(&mut self, category: &str, source: &Path, name: &str) {
        let Ok(metadata) = fs::symlink_metadata(source) else {
            self.line(&format!("  {}: not found", source.display()));
            return;
        };
        if is_link(&metadata) || !metadata.is_file() {
            self.line(&format!(
                "  {}: skipped: not a regular file",
                source.display()
            ));
            return;
        }
        if metadata.len() > self.env.options.max_file_bytes {
            self.line(&format!(
                "  {}: skipped: {} bytes is over the size limit",
                source.display(),
                metadata.len()
            ));
            return;
        }
        let Ok(bytes) = fs::read(source) else {
            self.line(&format!(
                "  {}: not copied: in use or no permission",
                source.display()
            ));
            return;
        };
        let text = String::from_utf8_lossy(&bytes);
        if secret::holds_credentials(source, &text) {
            let saved = self.secret_file(
                &format!("configs/{name}"),
                &format!("{} (holds credentials)", source.display()),
                &Secret::from_bytes(bytes),
            );
            if !saved {
                self.line(&format!(
                    "  {}: withheld, it holds credentials",
                    source.display()
                ));
            }
        } else if self.write_backup(category, name, &bytes) {
            self.line(&format!("  {}: copied", source.display()));
        }
    }
}

/// Windows refuses to start a process whose working directory is longer than `MAX_PATH`
/// (260), so a long destination would fail every command of every section. The fresh
/// result folder is the preferred directory (nothing in it can inject configuration);
/// past this length the temporary directory stands in, and failing that the inherited one.
const LONGEST_CWD: usize = 200;

fn neutral_cwd(result_root: &Path, temp_dir: &Path) -> Option<PathBuf> {
    [result_root, temp_dir]
        .into_iter()
        .find(|candidate| candidate.as_os_str().len() <= LONGEST_CWD)
        .map(Path::to_path_buf)
}
