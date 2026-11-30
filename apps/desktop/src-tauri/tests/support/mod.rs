//! Throwaway processes for the process-control tests: this test binary run again in a
//! helper role. Nothing outside what is spawned here is ever acted on.
//!
//! homedeck refuses to touch its own descendants, so a process a test may act on is
//! started by a launcher that exits at once, which leaves it outside the test's family.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio, exit};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::{Duration, Instant};

use homedeck_system::{
    ProcessAction, ProcessIdentity, ProcessInfo, is_running, list_processes, verify_target,
};
use tempfile::TempDir;

const ROLE_VARIABLE: &str = "HOMEDECK_DESKTOP_TEST_HELPER";
/// A helper exits when this file goes away.
const LEASE_VARIABLE: &str = "HOMEDECK_DESKTOP_TEST_LEASE";
const LAUNCH_PREFIX: &str = "launch:";
/// ...and after this long whatever happens.
const LIFETIME: Duration = Duration::from_secs(60);
const BEAT: Duration = Duration::from_millis(10);
pub(crate) const ACTIONS: [ProcessAction; 6] = [
    ProcessAction::LowerPriority,
    ProcessAction::RestorePriority,
    ProcessAction::Suspend,
    ProcessAction::Resume,
    ProcessAction::RequestClose,
    ProcessAction::Kill,
];
/// Generous, so a loaded machine does not fail a test that is merely slow.
pub(crate) const PATIENCE: Duration = Duration::from_secs(20);
/// Many beats long, so a helper that is slow is not mistaken for a stopped one.
pub(crate) const SILENCE: Duration = Duration::from_millis(600);

/// The body of every helper process; returns at once in an ordinary test run.
pub(crate) fn run_helper_if_asked() {
    let Ok(role) = std::env::var(ROLE_VARIABLE) else {
        return;
    };
    if let Some(detached) = role.strip_prefix(LAUNCH_PREFIX) {
        spawn_from_helper(detached);
        exit(0);
    }
    let lease: PathBuf = std::env::var_os(LEASE_VARIABLE).unwrap().into();
    let expires = Instant::now() + LIFETIME;
    report(&format!("ready {} {role}", std::process::id()));
    if role == "tree" {
        spawn_from_helper("leaf");
    }
    while Instant::now() < expires && lease.exists() {
        if role == "tick" {
            report("tick");
        }
        thread::sleep(BEAT);
    }
    exit(0);
}

fn report(text: &str) {
    let mut output = std::io::stdout();
    // Nobody is listening any more: there is nothing left to do.
    if writeln!(output, "@{text}@")
        .and_then(|()| output.flush())
        .is_err()
    {
        exit(0);
    }
}

fn helper_command(role: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "helper_process",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(ROLE_VARIABLE, role)
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    command
}

/// The tests stop helpers with `SIGSTOP`. In the test runner's own process group a stopped
/// member can make the kernel signal the whole group, the CI agent included, so every
/// helper family gets a group of its own.
fn leave_the_runners_process_group(command: &mut Command) {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    #[cfg(not(unix))]
    let _ = command;
}

/// Starts another helper that shares this one's output and lease. Deliberately not
/// waited for: the tests decide how each helper ends.
fn spawn_from_helper(role: &str) {
    let spawned = helper_command(role).stdout(Stdio::inherit()).spawn();
    assert!(spawned.is_ok(), "{spawned:?}");
}

pub(crate) fn eventually(what: &str, mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + PATIENCE;
    while !condition() {
        assert!(Instant::now() < deadline, "timed out waiting until {what}");
        thread::sleep(BEAT);
    }
}

pub(crate) fn entry(pid: u32) -> Option<ProcessInfo> {
    list_processes()
        .unwrap()
        .into_iter()
        .find(|process| process.pid == pid)
}

pub(crate) fn identity_of(process: &ProcessInfo) -> ProcessIdentity {
    ProcessIdentity {
        pid: process.pid,
        started_at_ms: process.started_at_ms.expect("a helper has a start time"),
    }
}

/// An action by something other than homedeck, going around the ledger.
pub(crate) fn act_directly(identity: ProcessIdentity, action: ProcessAction) {
    verify_target(identity, action)
        .and_then(|target| target.perform())
        .unwrap_or_else(|error| panic!("{action:?}: {error}"));
}

/// The helpers' shared output, and the directory whose removal tells them all to exit.
pub(crate) struct Helpers {
    reports: Receiver<Vec<String>>,
    lease: TempDir,
    spawned: Vec<ProcessIdentity>,
}

impl Helpers {
    fn start(role: &str) -> (Self, Child) {
        let lease = tempfile::tempdir().unwrap();
        let lease_file = lease.path().join("lease");
        std::fs::write(&lease_file, b"").unwrap();
        let mut command = helper_command(role);
        command
            .env(LEASE_VARIABLE, lease_file)
            .stdout(Stdio::piped());
        leave_the_runners_process_group(&mut command);
        let mut child = command.spawn().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let (sender, reports) = channel();
        thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                // `@word argument...@`; the test harness writes on the same stream.
                for text in line.split('@').skip(1).step_by(2) {
                    let words = text.split_whitespace().map(str::to_owned).collect();
                    if sender.send(words).is_err() {
                        return;
                    }
                }
            }
        });
        let helpers = Self {
            reports,
            lease,
            spawned: Vec::new(),
        };
        (helpers, child)
    }

    /// A direct child of the test, which homedeck therefore treats as its own.
    pub(crate) fn direct_child(role: &str) -> (Self, Child) {
        let (mut helpers, child) = Self::start(role);
        helpers.wait_for("ready");
        (helpers, child)
    }

    /// A process in `role` outside the test's family, and its identity.
    pub(crate) fn detached(role: &str) -> (Self, ProcessIdentity) {
        let (mut helpers, mut launcher) = Self::start(&format!("{LAUNCH_PREFIX}{role}"));
        assert!(launcher.wait().unwrap().success(), "the launcher failed");
        drop(launcher);
        let identity = helpers.adopt_ready();
        (helpers, identity)
    }

    /// Waits for the next helper to report ready, and for it to be actionable.
    pub(crate) fn adopt_ready(&mut self) -> ProcessIdentity {
        let report = self.wait_for("ready");
        let pid: u32 = report[1].parse().unwrap();
        let mut found = None;
        eventually("the helper is listed as actionable", || {
            found = entry(pid).filter(|process| process.protection.is_none());
            found.is_some()
        });
        let identity = identity_of(&found.unwrap());
        self.spawned.push(identity);
        identity
    }

    /// The next report that starts with `word`; others are discarded.
    pub(crate) fn wait_for(&mut self, word: &str) -> Vec<String> {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let report = self
                .reports
                .recv_timeout(left)
                .unwrap_or_else(|error| panic!("no `{word}` report: {error}"));
            if report.first().is_some_and(|first| first == word) {
                return report;
            }
        }
    }

    /// A ticking helper that has stopped: what was already in the pipe is read first.
    pub(crate) fn assert_frozen(&mut self) {
        let deadline = Instant::now() + PATIENCE;
        loop {
            assert!(
                Instant::now() < deadline,
                "the helper never stopped ticking"
            );
            match self.reports.recv_timeout(SILENCE) {
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => return,
                Err(RecvTimeoutError::Disconnected) => panic!("the helper is gone"),
            }
        }
    }

    /// A ticking helper that is running.
    pub(crate) fn assert_ticking(&mut self) {
        while self.reports.try_recv().is_ok() {}
        for _ in 0..3 {
            self.wait_for("tick");
        }
    }
}

impl Drop for Helpers {
    fn drop(&mut self) {
        // A suspended helper cannot notice its lease disappearing, so whatever is still
        // running is killed first. Removing the lease directory catches the rest.
        for &identity in &self.spawned {
            if is_running(identity)
                && let Ok(target) = verify_target(identity, ProcessAction::Kill)
            {
                let _already_gone = target.perform();
            }
        }
        let _removed_with_the_directory = std::fs::remove_dir_all(self.lease.path());
    }
}
