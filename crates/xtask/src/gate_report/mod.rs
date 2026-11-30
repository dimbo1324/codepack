//! A durable, machine-readable record of one `cargo xtask gate` run (audit 2026-09-07,
//! G-2).
//!
//! Before this, nine of the gate's ten sections wrote straight to the console and kept
//! nothing; `tests` alone captured its output, for the CI annotations `run_tests`'s own
//! doc comment explains. A run that scrolled past is a run nobody can point at
//! afterward — no file to attach to a report, no per-section timing to say which part
//! got slow, no comparison with yesterday's run.
//!
//! **What this captures a full log for, and what it only times.** A gate section that
//! is one external command with its own argument list (`cargo fmt --check`, `cargo
//! clippy`, `cargo test`, `cargo deny check`) gets its combined stdout/stderr written to
//! `NN-name.log`, exactly what `run_tests` already did for `tests` alone. A section that
//! is itself several pnpm invocations, or an in-process check that prints straight to
//! this process's own stdout (`sync_agents::run`, `report_redaction::check`,
//! `network_isolation::check`, `installer::check_gate`, `frontend::gate_checks`,
//! `scripts::gate_checks`, `ignored_advisories::check`) is only timed and recorded
//! pass/fail in the summary — capturing "everything printed by arbitrary code" would
//! mean redirecting this process's own stdout globally, a change with its own
//! correctness risk for a benefit (a saved copy of output that is already fast and
//! already terse) smaller than the risk. Every section's live console output is
//! therefore unchanged from before this existed; the difference is that the command
//! sections *also* land in a file, and every section's timing lands in the summary.
//!
//! **The trade `run_step` makes.** Capturing a command's output (rather than letting it
//! inherit this process's stdout/stderr and stream live) means the console shows nothing
//! until that command finishes, then shows all of it at once. `run_tests` already made
//! this exact trade for the one section most likely to produce a long, important list of
//! names; this generalizes it to the gate's other command-backed sections. None of them
//! runs long enough — a few seconds each, `clippy` sometimes tens of seconds on a cold
//! cache — for losing line-by-line progress to cost more than a durable log is worth. A
//! byte-correct tee across two OS pipes into one shared file needs real synchronization
//! to avoid interleaving them mid-line; that machinery bought nothing here that capturing
//! does not already give more simply.
//!
//! **Where reports live, and why.** `target/gate-logs/<timestamp>/` — `target/` because
//! this is a build artifact: already `.gitignore`d, already swept by `cargo clean` and
//! the `clean-project` script, and never at risk of landing in the project's own
//! self-export. `latest/` is a plain copy of the most recent run's directory rather than
//! a symlink: creating a symlink on Windows needs `SeCreateSymbolicLinkPrivilege`, a
//! permission most accounts do not hold outside Developer Mode, and a report tool that
//! sometimes fails to write its own "latest" pointer would be worse than one that always
//! copies a few small text files.

mod housekeeping;
mod junit;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use homedeck_core::time::UtcDateTime;
use housekeeping::{append_to_file, git_head_commit, refresh_latest, rotate_old_runs};
use junit::junit_xml;

/// Runs older than this many gate invocations are deleted, oldest first — a gate run
/// most often exists to diagnose the one that just happened, not to be an archive.
const KEPT_RUNS: usize = 20;

enum SectionStatus {
    Ok,
    Failed,
}

struct SectionRecord {
    name: String,
    status: SectionStatus,
    duration: Duration,
    /// `None` for a timed-only section — see the module doc's capture-vs-time split.
    log_file: Option<String>,
    /// Set only for a failed `tests` section: the names cargo reported under its own
    /// `failures:` block, so the summary names them without a reader opening the log.
    failed_tests: Vec<String>,
}

pub(crate) struct GateReport {
    root: PathBuf,
    dir: PathBuf,
    started_at: UtcDateTime,
    sections: Vec<SectionRecord>,
}

/// A section name as a file-name fragment: a name such as `"format (ai-api)"` becomes
/// `"format-ai-api"`,
/// not `"format--ai-api-"` — collapsed and trimmed so a name that already used dashes
/// (most of them do) does not visibly double them up.
fn slug(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_was_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            out.push('-');
            last_was_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

impl GateReport {
    pub(crate) fn start(root: &Path) -> Result<Self, String> {
        let started_at = UtcDateTime::now();
        // Colons are not valid in a Windows path component; the audit's own mockup
        // directory name substitutes dashes for exactly this reason.
        let dir_name = started_at.format_iso8601_utc().replace(':', "-");
        let dir = root.join("target/gate-logs").join(&dir_name);
        std::fs::create_dir_all(&dir)
            .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
        Ok(Self {
            root: root.to_path_buf(),
            dir,
            started_at,
            sections: Vec::new(),
        })
    }

    /// One gate section that is a single external command. Captures combined
    /// stdout/stderr (stdout first, then stderr — matching how `run_tests` already
    /// prints the two), prints it exactly as a live-streamed command would have shown
    /// it overall, writes it to this run's directory, and records the section's outcome
    /// and timing. See the module doc for why this captures rather than streams.
    pub(crate) fn run_step(
        &mut self,
        label: &str,
        program: &str,
        args: &[&str],
    ) -> Result<(), String> {
        println!("\n=== {label} ===");
        println!("$ {program} {}", args.join(" "));
        let started = Instant::now();
        let outcome = Command::new(program)
            .args(args)
            .current_dir(&self.root)
            .output();
        let elapsed = started.elapsed();

        let (ok, combined) = match outcome {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
                let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
                print!("{stdout}");
                eprint!("{stderr}");
                (output.status.success(), format!("{stdout}{stderr}"))
            }
            Err(error) => {
                let message = format!("failed to launch `{program}`: {error}");
                eprintln!("{message}");
                (false, message)
            }
        };

        self.record(label, ok, elapsed, Some(&combined), Vec::new())?;
        if ok { Ok(()) } else { Err(label.to_string()) }
    }

    /// Times an in-process or multi-command section without capturing its own output —
    /// see the module doc for why. `body` prints to the console exactly as it always
    /// has; the returned message is printed here, because the gate keeps only the
    /// section's label and an in-process check's explanation would otherwise be lost.
    pub(crate) fn timed_section(
        &mut self,
        label: &str,
        body: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        println!("\n=== {label} ===");
        let started = Instant::now();
        let result = body();
        let elapsed = started.elapsed();
        if let Err(message) = &result {
            eprintln!("{message}");
        }
        self.record(label, result.is_ok(), elapsed, None, Vec::new())?;
        result
    }

    /// Records the `tests` section from output `run_tests` already captured for its own
    /// CI-annotation purposes — recorded here rather than run a second time, and the
    /// section's own failed-test names ride along so the summary can list them without
    /// a reader opening the log.
    pub(crate) fn record_tests(
        &mut self,
        combined: &str,
        ok: bool,
        elapsed: Duration,
        failed_tests: Vec<String>,
    ) -> Result<(), String> {
        self.record("tests", ok, elapsed, Some(combined), failed_tests.clone())?;
        let junit_path = self
            .dir
            .join(format!("{:02}-tests.junit.xml", self.sections.len().max(1)));
        let junit = junit_xml(combined, elapsed, &failed_tests);
        std::fs::write(&junit_path, junit)
            .map_err(|error| format!("cannot write {}: {error}", junit_path.display()))
    }

    fn record(
        &mut self,
        name: &str,
        ok: bool,
        duration: Duration,
        content: Option<&str>,
        failed_tests: Vec<String>,
    ) -> Result<(), String> {
        let log_file = match content {
            Some(content) => {
                let file_name = format!("{:02}-{}.log", self.sections.len() + 1, slug(name));
                let path = self.dir.join(&file_name);
                std::fs::write(&path, content)
                    .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
                Some(file_name)
            }
            None => None,
        };
        self.sections.push(SectionRecord {
            name: name.to_string(),
            status: if ok {
                SectionStatus::Ok
            } else {
                SectionStatus::Failed
            },
            duration,
            log_file,
            failed_tests,
        });
        Ok(())
    }

    /// Writes `00-summary.txt`, refreshes `target/gate-logs/latest/`, deletes runs past
    /// [`KEPT_RUNS`], and — under CI — appends the same summary to
    /// `$GITHUB_STEP_SUMMARY` so it is visible on the run's own page without a log or an
    /// artifact download.
    ///
    /// Best-effort on every housekeeping step past the summary file itself: a report
    /// tool that fails the whole gate because `latest/` could not be refreshed would be
    /// worse than one that reports the gate's real result and warns about its own
    /// bookkeeping separately.
    pub(crate) fn finish(&self, overall_ok: bool) {
        let summary = self.render_summary(overall_ok);
        let summary_path = self.dir.join("00-summary.txt");
        if let Err(error) = std::fs::write(&summary_path, &summary) {
            eprintln!(
                "gate report: cannot write {}: {error}",
                summary_path.display()
            );
        }
        println!("\n{summary}");
        println!("gate report: {}", self.dir.display());

        if let Err(error) = refresh_latest(&self.root, &self.dir) {
            eprintln!("gate report: could not refresh target/gate-logs/latest: {error}");
        }
        if let Err(error) = rotate_old_runs(&self.root) {
            eprintln!("gate report: could not rotate old runs: {error}");
        }
        if let Ok(step_summary_path) = std::env::var("GITHUB_STEP_SUMMARY")
            && let Err(error) = append_to_file(&step_summary_path, &summary)
        {
            eprintln!("gate report: could not append to $GITHUB_STEP_SUMMARY: {error}");
        }
    }

    fn render_summary(&self, overall_ok: bool) -> String {
        let commit = git_head_commit(&self.root);
        let mut out = format!(
            "gate {}   repository: {commit}\n",
            self.started_at.format_iso8601_utc()
        );
        out.push_str(&"-".repeat(70));
        out.push('\n');

        let mut total = Duration::ZERO;
        for section in &self.sections {
            total += section.duration;
            let status = match section.status {
                SectionStatus::Ok => "ok",
                SectionStatus::Failed => "FAILED",
            };
            out.push_str(&format!(
                "  {:<20} {:<8} {:>7.1}s\n",
                section.name,
                status,
                section.duration.as_secs_f64()
            ));
            // Only for a failed section: a passing one needs no pointer anywhere, and
            // showing it for every section would repeat what the directory listing
            // already says once, at the top.
            if let (SectionStatus::Failed, Some(log_file)) = (&section.status, &section.log_file) {
                out.push_str(&format!("      see {log_file}\n"));
            }
            for test_name in &section.failed_tests {
                out.push_str(&format!("      {test_name}\n"));
            }
        }
        out.push_str(&"-".repeat(70));
        out.push('\n');

        let failed_names: Vec<&str> = self
            .sections
            .iter()
            .filter(|section| matches!(section.status, SectionStatus::Failed))
            .map(|section| section.name.as_str())
            .collect();
        if overall_ok {
            out.push_str(&format!("result: ok, total {:.1}s\n", total.as_secs_f64()));
        } else {
            out.push_str(&format!(
                "result: FAILED ({}), total {:.1}s\n",
                failed_names.join(", "),
                total.as_secs_f64()
            ));
        }
        out
    }
}
