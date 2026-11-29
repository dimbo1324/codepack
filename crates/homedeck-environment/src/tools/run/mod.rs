//! Running one tool under limits: no shell, no input, bounded output, a hard deadline,
//! and no console window.

mod capture;
#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(not(windows), path = "unix.rs")]
mod platform;
#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use homedeck_core::CancellationToken;

use capture::Capture;

const POLL_INTERVAL: Duration = Duration::from_millis(10);
/// The longest wait for output after the tool exits. The pipes normally close with it;
/// this is only spent when something it started keeps one open, and it is generous so
/// that a loaded machine does not lose the output of a tool that has already finished.
const DRAIN_GRACE: Duration = Duration::from_secs(5);
/// A file that was written a moment ago can briefly refuse to start on Unix.
const BUSY_RETRIES: u32 = 5;

/// Settings that keep a version query from touching the network: update notices,
/// telemetry, and shims that download the tool or toolchain they stand for
/// (invariant I1). `NoDefaultCurrentDirectoryInExePath` stops `cmd.exe` from looking in
/// the current directory before `PATH`.
const QUIET_ENVIRONMENT: &[(&str, &str)] = &[
    ("NoDefaultCurrentDirectoryInExePath", "1"),
    ("COREPACK_ENABLE_NETWORK", "0"),
    ("COREPACK_ENABLE_DOWNLOAD_PROMPT", "0"),
    ("NO_UPDATE_NOTIFIER", "1"),
    ("npm_config_update_notifier", "false"),
    ("npm_config_manage_package_manager_versions", "false"),
    ("YARN_ENABLE_TELEMETRY", "0"),
    ("DENO_NO_UPDATE_CHECK", "1"),
    ("DOTNET_CLI_TELEMETRY_OPTOUT", "1"),
    ("DOTNET_NOLOGO", "1"),
    ("DOTNET_SKIP_FIRST_TIME_EXPERIENCE", "1"),
    ("DOTNET_CLI_WORKLOAD_UPDATE_NOTIFY_DISABLE", "1"),
    ("GOTOOLCHAIN", "local"),
    ("GH_NO_UPDATE_NOTIFIER", "1"),
    ("RUSTUP_AUTO_INSTALL", "0"),
];

pub(super) enum Outcome {
    /// `output` is standard output followed by standard error, each capped.
    Exited {
        success: bool,
        output: String,
    },
    TimedOut,
    Cancelled,
    Failed,
}

pub(super) struct Probe<'a> {
    /// An absolute path produced by the resolver.
    pub(super) executable: &'a Path,
    /// Constants from the tool table, which is what makes a batch file safe to start.
    pub(super) arguments: &'static [&'static str],
    pub(super) search_path: &'a OsStr,
    pub(super) timeout: Duration,
}

impl Probe<'_> {
    pub(super) fn run(&self, cancel: &CancellationToken) -> Outcome {
        if is_unsafe_batch_path(self.executable) {
            return Outcome::Failed;
        }
        let Some(mut child) = spawn(&mut self.command()) else {
            return Outcome::Failed;
        };
        let stdout = Capture::start(child.stdout.take());
        let stderr = Capture::start(child.stderr.take());
        let started = Instant::now();

        let success = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status.success(),
                Ok(None) => {}
                Err(_) => {
                    stop(&mut child);
                    return Outcome::Failed;
                }
            }
            if cancel.is_cancelled() {
                stop(&mut child);
                return Outcome::Cancelled;
            }
            if started.elapsed() >= self.timeout {
                stop(&mut child);
                return Outcome::TimedOut;
            }
            std::thread::sleep(POLL_INTERVAL);
        };

        let deadline = Instant::now() + DRAIN_GRACE;
        let mut output = stdout.finish(deadline, cancel);
        output.push(b'\n');
        output.extend(stderr.finish(deadline, cancel));
        Outcome::Exited {
            success,
            output: String::from_utf8_lossy(&output).into_owned(),
        }
    }

    fn command(&self) -> Command {
        let mut command = Command::new(self.executable);
        command
            .args(self.arguments)
            .env("PATH", self.search_path)
            .envs(QUIET_ENVIRONMENT.iter().copied())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // The tool's own directory: already trusted by being on `PATH`, and free of the
        // project files that would otherwise steer version managers.
        if let Some(directory) = self.executable.parent() {
            command.current_dir(directory);
        }
        platform::isolate(&mut command);
        command
    }
}

/// The standard library starts `.cmd` and `.bat` files through `cmd.exe` and escapes the
/// arguments, but a `%` in the script's own path would still be expanded.
fn is_unsafe_batch_path(path: &Path) -> bool {
    let is_batch = path.extension().is_some_and(|extension| {
        extension.eq_ignore_ascii_case("cmd") || extension.eq_ignore_ascii_case("bat")
    });
    cfg!(windows) && is_batch && path.to_string_lossy().contains('%')
}

fn spawn(command: &mut Command) -> Option<Child> {
    for _ in 0..BUSY_RETRIES {
        match command.spawn() {
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(POLL_INTERVAL);
            }
            result => return result.ok(),
        }
    }
    command.spawn().ok()
}

/// Ends the tool together with whatever it started: a wrapper script's real work happens
/// in a child of its own.
fn stop(child: &mut Child) {
    platform::kill_tree(child.id());
    // Both fail only when the process is already gone, which is the goal.
    let _ = child.kill();
    let _ = child.wait();
}
