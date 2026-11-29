//! What codepack changed about other processes, and the guarantee that it does not
//! leave one frozen.
//!
//! The ledger is keyed by pid **and start time**, so a note about a process can never be
//! applied to a later one that reuses its pid. It records a change only after the
//! operating system accepted it. [`ProcessControl::resume_all_suspended`] runs on every
//! way the application closes; after it, no further process is paused.
//!
//! The limit of that guarantee: it covers a process that exits normally. One that is
//! itself killed (Task Manager, `SIGKILL`) runs nothing, and a pause it made stays.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use codepack_core::{LogEvent, LogLevel, ProgressEvent};
use codepack_engine::LogSink;
use codepack_system::{
    ActionError, ProcessAction, ProcessIdentity, VerifiedTarget, is_running, list_processes,
    process_tree, verify_target,
};
use serde::Serialize;

use crate::error::{OS_ERROR_CODE, ProcessCommandError};

use super::ProcessResult;

/// The refusal to pause a process codepack has already paused: on Windows suspensions
/// are counted, and a second one would outlive the single resume codepack owes it.
pub const ALREADY_SUSPENDED: &str = "already_suspended";
/// The refusal to resume a process codepack did not pause ([`ResumePolicy::OwnOnly`]).
pub const NOT_SUSPENDED: &str = "not_suspended";

/// The identifier process actions carry in the activity log, where an export has its run.
const LOG_RUN_ID: &str = "system";
const UNKNOWN_NAME: &str = "unknown";
const EXIT_RESUME: &str = "resume_on_exit";
const KILL_TREE: &str = "kill_tree";

/// Whether a process codepack did not pause may be resumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumePolicy {
    /// Windows: resuming removes one suspension from every thread, whoever placed it, so
    /// on a process codepack did not pause it would undo a debugger's work, or the
    /// program's own.
    OwnOnly,
    /// Linux and macOS: continuing a process that is not stopped changes nothing, and
    /// continuing one somebody else stopped is what was asked for.
    Any,
}

impl ResumePolicy {
    pub const fn of_host() -> Self {
        if cfg!(windows) {
            Self::OwnOnly
        } else {
            Self::Any
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ManagedProcess {
    pub pid: u32,
    pub started_at_ms: u64,
    pub suspended: bool,
    pub lowered: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProcessActionReport {
    pub pid: u32,
    pub action: ProcessAction,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProcessFailure {
    pub pid: u32,
    pub code: String,
    pub message: String,
}

impl ProcessFailure {
    fn new(pid: u32, error: ProcessCommandError) -> Self {
        Self {
            pid,
            code: error.code,
            message: error.message,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct KillTreeReport {
    pub killed: Vec<u32>,
    pub failed: Vec<ProcessFailure>,
}

struct Changes {
    name: String,
    suspended: bool,
    lowered: bool,
}

#[derive(Default)]
struct Ledger {
    processes: HashMap<ProcessIdentity, Changes>,
    /// The exit cleanup has run.
    closed: bool,
}

impl Ledger {
    fn is_suspended(&self, identity: ProcessIdentity) -> bool {
        self.processes
            .get(&identity)
            .is_some_and(|changes| changes.suspended)
    }

    /// Records an action the operating system accepted.
    fn note(&mut self, identity: ProcessIdentity, action: ProcessAction, name: &str) {
        let changes = self.processes.entry(identity).or_insert_with(|| Changes {
            name: name.to_string(),
            suspended: false,
            lowered: false,
        });
        match action {
            ProcessAction::Suspend => changes.suspended = true,
            ProcessAction::Resume => changes.suspended = false,
            ProcessAction::LowerPriority => changes.lowered = true,
            ProcessAction::RestorePriority => changes.lowered = false,
            ProcessAction::RequestClose => {}
            // The process is going away, and everything noted about it with it.
            ProcessAction::Kill => {
                changes.suspended = false;
                changes.lowered = false;
            }
        }
        if !changes.suspended && !changes.lowered {
            self.processes.remove(&identity);
        }
    }
}

type ActivityLog = Box<dyn Fn() -> Option<LogSink> + Send + Sync>;

pub struct ProcessControl {
    ledger: Mutex<Ledger>,
    policy: ResumePolicy,
    activity_log: ActivityLog,
}

impl Default for ProcessControl {
    fn default() -> Self {
        Self::new(ResumePolicy::of_host(), crate::commands::open_activity_log)
    }
}

impl ProcessControl {
    /// `activity_log` is asked for a sink each time there is something to write; tests
    /// point it at a temporary directory.
    pub fn new(
        policy: ResumePolicy,
        activity_log: impl Fn() -> Option<LogSink> + Send + Sync + 'static,
    ) -> Self {
        Self {
            ledger: Mutex::default(),
            policy,
            activity_log: Box::new(activity_log),
        }
    }

    /// A panic while the lock was held can at worst have missed one note; refusing every
    /// later action, the exit cleanup included, would leave processes frozen.
    fn lock(&self) -> MutexGuard<'_, Ledger> {
        self.ledger.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Verifies the target, performs `action` on it and notes what changed.
    pub fn perform(
        &self,
        identity: ProcessIdentity,
        action: ProcessAction,
    ) -> ProcessResult<ProcessActionReport> {
        let result = self.attempt(identity, action);
        match &result {
            Ok(report) => self.record(action_label(action), identity.pid, &report.name, None),
            Err(failure) => self.record(
                action_label(action),
                identity.pid,
                &self.name_of(identity),
                Some(failure),
            ),
        }
        result
    }

    fn attempt(
        &self,
        identity: ProcessIdentity,
        action: ProcessAction,
    ) -> ProcessResult<ProcessActionReport> {
        // Outside the lock, because it lists every process. The target keeps the checked
        // process pinned until it is performed.
        let target = verify_target(identity, action)?;
        // Held across the action and the note, so that two pauses cannot both pass the
        // check, and the exit cleanup cannot miss one that is under way.
        let mut ledger = self.lock();
        self.refusal(&ledger, identity, action)?;
        let outcome = target.perform()?;
        ledger.note(identity, action, &outcome.name);
        Ok(ProcessActionReport {
            pid: outcome.pid,
            action: outcome.action,
            name: outcome.name,
        })
    }

    fn refusal(
        &self,
        ledger: &Ledger,
        identity: ProcessIdentity,
        action: ProcessAction,
    ) -> ProcessResult<()> {
        let pid = identity.pid;
        let suspended = ledger.is_suspended(identity);
        match action {
            ProcessAction::Suspend if ledger.closed => Err(ProcessCommandError::new(
                OS_ERROR_CODE,
                "codepack is closing and will not pause another process",
            )),
            ProcessAction::Suspend if suspended => Err(ProcessCommandError::new(
                ALREADY_SUSPENDED,
                format!("codepack has already paused process {pid}"),
            )),
            ProcessAction::Resume if !suspended && self.policy == ResumePolicy::OwnOnly => {
                Err(ProcessCommandError::new(
                    NOT_SUSPENDED,
                    format!(
                        "codepack did not pause process {pid} and will not resume it: that \
                         would undo a suspension something else placed on its threads"
                    ),
                ))
            }
            _ => Ok(()),
        }
    }

    /// Ends `root` and everything below it, descendants first.
    pub fn kill_tree(&self, root: ProcessIdentity) -> ProcessResult<KillTreeReport> {
        match process_tree(root) {
            Ok(tree) => Ok(self.kill_all(tree)),
            Err(error) => {
                let failure = ProcessCommandError::from(error);
                self.record(KILL_TREE, root.pid, &self.name_of(root), Some(&failure));
                Err(failure)
            }
        }
    }

    /// Ends each of `targets` in order. One that cannot be ended is reported and does
    /// not stop the rest.
    pub fn kill_all(&self, targets: Vec<ProcessIdentity>) -> KillTreeReport {
        let mut report = KillTreeReport::default();
        for identity in targets {
            match self.perform(identity, ProcessAction::Kill) {
                Ok(done) => report.killed.push(done.pid),
                Err(error) => report.failed.push(ProcessFailure::new(identity.pid, error)),
            }
        }
        report
    }

    /// What codepack changed and has not undone, ordered by pid. Processes that have
    /// exited are forgotten here.
    pub fn managed(&self) -> Vec<ManagedProcess> {
        let mut ledger = self.lock();
        ledger.processes.retain(|&identity, _| is_running(identity));
        let mut managed: Vec<ManagedProcess> = ledger
            .processes
            .iter()
            .map(|(identity, changes)| ManagedProcess {
                pid: identity.pid,
                started_at_ms: identity.started_at_ms,
                suspended: changes.suspended,
                lowered: changes.lowered,
            })
            .collect();
        managed.sort_by_key(|process| (process.pid, process.started_at_ms));
        managed
    }

    /// Resumes everything codepack paused, and stops it pausing anything else. Returns
    /// what could not be resumed; those stay noted, so a later call tries them again.
    ///
    /// Safe to call more than once, which the shutdown paths do.
    pub fn resume_all_suspended(&self) -> Vec<ProcessFailure> {
        let mut ledger = self.lock();
        ledger.closed = true;
        let suspended: Vec<(ProcessIdentity, String)> = ledger
            .processes
            .iter()
            .filter(|(_, changes)| changes.suspended)
            .map(|(&identity, changes)| (identity, changes.name.clone()))
            .collect();

        let mut failures = Vec::new();
        for (identity, name) in suspended {
            let resumed =
                verify_target(identity, ProcessAction::Resume).and_then(VerifiedTarget::perform);
            match resumed {
                Ok(_) => {
                    ledger.note(identity, ProcessAction::Resume, &name);
                    self.record(EXIT_RESUME, identity.pid, &name, None);
                }
                Err(error) => {
                    let gone = matches!(
                        error,
                        ActionError::NotFound { .. } | ActionError::IdentityChanged { .. }
                    );
                    if gone {
                        ledger.processes.remove(&identity);
                    }
                    let failure = ProcessCommandError::from(error);
                    self.record(EXIT_RESUME, identity.pid, &name, Some(&failure));
                    if !gone {
                        failures.push(ProcessFailure::new(identity.pid, failure));
                    }
                }
            }
        }
        failures
    }

    /// For the log line of a failed action, which has no outcome to take a name from.
    fn name_of(&self, identity: ProcessIdentity) -> String {
        if let Some(changes) = self.lock().processes.get(&identity) {
            return changes.name.clone();
        }
        list_processes()
            .ok()
            .and_then(|processes| {
                processes.into_iter().find(|process| {
                    process.pid == identity.pid
                        && process.started_at_ms == Some(identity.started_at_ms)
                })
            })
            .map_or_else(|| UNKNOWN_NAME.to_string(), |process| process.name)
    }

    /// One activity-log line per action. [`LogSink`] redacts it (invariant I3); the name
    /// is quoted so that one holding a line break cannot forge a second entry.
    fn record(&self, what: &str, pid: u32, name: &str, failure: Option<&ProcessCommandError>) {
        let Some(sink) = (self.activity_log)() else {
            return;
        };
        let (level, outcome) = match failure {
            None => (LogLevel::Info, "ok".to_string()),
            Some(error) => (LogLevel::Warn, format!("failed ({error})")),
        };
        let message = format!("process {what}: pid {pid}, name {name:?}, outcome {outcome}");
        sink.record(LOG_RUN_ID, &ProgressEvent::Log(LogEvent { level, message }));
    }
}

/// The action's wire spelling.
fn action_label(action: ProcessAction) -> &'static str {
    match action {
        ProcessAction::LowerPriority => "lower_priority",
        ProcessAction::RestorePriority => "restore_priority",
        ProcessAction::Suspend => "suspend",
        ProcessAction::Resume => "resume",
        ProcessAction::RequestClose => "request_close",
        ProcessAction::Kill => "kill",
    }
}

#[cfg(test)]
mod tests;
