//! Running one local command under limits: no shell, no input, bounded output, a hard
//! deadline, cancellation, and no console window. The only door to the OS's tools, so
//! "nothing here reaches the network" is something to check in one place.

mod capture;
mod oem;
mod platform;
mod powershell;
mod resolve;

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use homedeck_core::CancellationToken;

use capture::Capture;
pub(crate) use powershell::powershell;
pub(crate) use resolve::resolve;

const POLL_INTERVAL: Duration = Duration::from_millis(10);
/// The longest wait for output after the command exits; only spent when something it
/// started keeps a pipe open.
const DRAIN_GRACE: Duration = Duration::from_secs(5);

/// Settings that keep a listing from touching the network: update notices, telemetry,
/// and shims that download a tool or a toolchain, or refresh a package index first.
const QUIET_ENVIRONMENT: &[(&str, &str)] = &[
    ("NoDefaultCurrentDirectoryInExePath", "1"),
    ("COREPACK_ENABLE_NETWORK", "0"),
    ("COREPACK_ENABLE_DOWNLOAD_PROMPT", "0"),
    ("NO_UPDATE_NOTIFIER", "1"),
    ("npm_config_update_notifier", "false"),
    ("npm_config_manage_package_manager_versions", "false"),
    ("PIP_DISABLE_PIP_VERSION_CHECK", "1"),
    ("YARN_ENABLE_TELEMETRY", "0"),
    ("DENO_NO_UPDATE_CHECK", "1"),
    ("DOTNET_CLI_TELEMETRY_OPTOUT", "1"),
    ("DOTNET_NOLOGO", "1"),
    ("DOTNET_SKIP_FIRST_TIME_EXPERIENCE", "1"),
    ("DOTNET_CLI_WORKLOAD_UPDATE_NOTIFY_DISABLE", "1"),
    ("GOTOOLCHAIN", "local"),
    ("GH_NO_UPDATE_NOTIFIER", "1"),
    ("RUSTUP_AUTO_INSTALL", "0"),
    ("HOMEBREW_NO_AUTO_UPDATE", "1"),
    ("HOMEBREW_NO_ANALYTICS", "1"),
    ("HOMEBREW_NO_INSTALL_CLEANUP", "1"),
    ("HOMEBREW_NO_ENV_HINTS", "1"),
    ("DOCKER_CLI_HINTS", "false"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("SCOOP_NO_UPDATE", "1"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommandSpec {
    /// A bare name, looked up on `PATH`, or an absolute path.
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    /// Variables removed from what the command inherits.
    pub env_remove: Vec<String>,
    pub cwd: Option<PathBuf>,
    /// This command's own cap; the section's remaining budget applies too.
    pub timeout: Option<Duration>,
}

impl CommandSpec {
    pub(crate) fn new<S: AsRef<str>>(program: &str, args: &[S]) -> Self {
        Self {
            program: program.to_string(),
            args: args.iter().map(|arg| arg.as_ref().to_string()).collect(),
            env: Vec::new(),
            env_remove: Vec::new(),
            cwd: None,
            timeout: None,
        }
    }

    pub(crate) fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// The command as a line, for the report. Arguments only, never their output.
    pub(crate) fn display(&self) -> String {
        let name = std::path::Path::new(&self.program).file_name().map_or_else(
            || self.program.clone(),
            |name| name.to_string_lossy().into_owned(),
        );
        if self.args.iter().any(|arg| arg == "-EncodedCommand") {
            return "a PowerShell script".to_string();
        }
        if self.args.is_empty() {
            name
        } else {
            format!("{name} {}", self.args.join(" "))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// The exit code, or `-1` when a signal ended the command.
    Exited(i32),
    NotFound,
    TimedOut,
    Cancelled,
    SpawnFailed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommandOutput {
    pub outcome: Outcome,
    pub stdout: String,
    pub stderr: String,
    pub truncated: bool,
}

impl CommandOutput {
    pub(crate) fn failed(outcome: Outcome) -> Self {
        Self {
            outcome,
            stdout: String::new(),
            stderr: String::new(),
            truncated: false,
        }
    }

    /// Whether the command gave an answer worth keeping: it ran, and either succeeded or
    /// said something. Many tools exit non-zero while still listing what they could.
    pub(crate) fn usable(&self) -> bool {
        match self.outcome {
            Outcome::Exited(0) => true,
            Outcome::Exited(_) => !self.stdout.trim().is_empty(),
            _ => false,
        }
    }
}

/// Where commands run. A trait so a test can stand in a fake with a canned answer.
pub(crate) trait CommandRunner: Send + Sync {
    fn run(
        &self,
        spec: &CommandSpec,
        budget: Duration,
        cancel: &CancellationToken,
    ) -> CommandOutput;
}

pub(crate) struct SystemRunner;

impl CommandRunner for SystemRunner {
    fn run(
        &self,
        spec: &CommandSpec,
        budget: Duration,
        cancel: &CancellationToken,
    ) -> CommandOutput {
        let Some(executable) = resolve(&spec.program) else {
            return CommandOutput::failed(Outcome::NotFound);
        };
        if cancel.is_cancelled() {
            return CommandOutput::failed(Outcome::Cancelled);
        }
        let limit = spec.timeout.map_or(budget, |own| own.min(budget));
        let wrapped;
        let (spec, executable) = if cfg!(windows) && oem::is_oem_tool(&spec.program) {
            let tool = oem::system32(&spec.program).unwrap_or(executable);
            wrapped = oem::wrap(spec, &tool);
            match resolve(&wrapped.program) {
                Some(shell) => (&wrapped, shell),
                None => return CommandOutput::failed(Outcome::NotFound),
            }
        } else {
            (spec, executable)
        };
        let mut command = Command::new(&executable);
        for name in &spec.env_remove {
            command.env_remove(name);
        }
        command
            .args(&spec.args)
            .envs(QUIET_ENVIRONMENT.iter().copied())
            .envs(spec.env.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(cwd) = &spec.cwd {
            command.current_dir(cwd);
        }
        platform::isolate(&mut command);
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                return CommandOutput::failed(Outcome::SpawnFailed(error.kind().to_string()));
            }
        };
        let stdout = Capture::start(child.stdout.take());
        let stderr = Capture::start(child.stderr.take());
        let started = Instant::now();

        let outcome = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Outcome::Exited(status.code().unwrap_or(-1)),
                Ok(None) => {}
                Err(error) => {
                    stop(&mut child);
                    break Outcome::SpawnFailed(error.kind().to_string());
                }
            }
            if cancel.is_cancelled() {
                stop(&mut child);
                break Outcome::Cancelled;
            }
            if started.elapsed() >= limit {
                stop(&mut child);
                break Outcome::TimedOut;
            }
            std::thread::sleep(POLL_INTERVAL);
        };

        let deadline = Instant::now() + DRAIN_GRACE;
        let (out, cut_out) = stdout.finish(deadline, cancel);
        let (err, cut_err) = stderr.finish(deadline, cancel);
        CommandOutput {
            outcome,
            stdout: decode(&out),
            stderr: decode(&err),
            truncated: cut_out || cut_err,
        }
    }
}

/// Ends the command together with whatever it started: a wrapper's real work happens in a
/// child of its own.
fn stop(child: &mut std::process::Child) {
    platform::kill_tree(child.id());
    // Both fail only when the process is already gone, which is the goal.
    let _ = child.kill();
    let _ = child.wait();
}

/// UTF-8, lossily, with a byte-order mark dropped: PowerShell and several Windows tools
/// write one.
pub(crate) fn decode(bytes: &[u8]) -> String {
    if looks_like_utf16le(bytes) {
        let body = bytes.strip_prefix(&[0xFF, 0xFE]).unwrap_or(bytes);
        let units: Vec<u16> = body
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    String::from_utf8_lossy(bytes).into_owned()
}

/// `wsl -l -v` and a few other Windows tools write UTF-16LE to a pipe: a byte-order mark,
/// or text whose every second byte is zero.
fn looks_like_utf16le(bytes: &[u8]) -> bool {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        return true;
    }
    let sample = &bytes[..bytes.len().min(512)];
    sample.len() >= 4
        && sample.len().is_multiple_of(2)
        && sample
            .chunks_exact(2)
            .all(|pair| pair[1] == 0 && pair[0] != 0)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod decode_tests {
    use super::decode;

    #[test]
    fn utf16_output_is_decoded_not_shown_as_nul_separated_letters() {
        let wide: Vec<u8> = "NAME  Ubuntu"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(decode(&wide), "NAME  Ubuntu");
        let mut with_mark = vec![0xFF, 0xFE];
        with_mark.extend(wide);
        assert_eq!(decode(&with_mark), "NAME  Ubuntu");
    }

    #[test]
    fn utf8_text_with_cyrillic_is_unchanged() {
        assert_eq!(decode("Привет".as_bytes()), "Привет");
        assert_eq!(decode(b"\xEF\xBB\xBFabc"), "abc");
    }
}
