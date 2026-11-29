//! What homedeck changed about other processes, and the guarantee that it does not
//! leave one frozen.
//!
//! The ledger is keyed by pid **and start time**, so a note about a process can never be
//! applied to a later one that reuses its pid. It records a change only after the
//! operating system accepted it. [`ProcessControl::resume_all_suspended`] runs on every
//! way the application closes; after it, no further process is paused.
//!
//! A process that exits normally or on `SIGTERM`/`SIGINT`/`SIGHUP` (see `signals`) runs
//! that cleanup. One that is killed outright (Task Manager, `SIGKILL`), or lost to a crash
//! or a logoff, does not, so the paused processes are also written to a journal
//! ([`journal`]) after every change, and the next start reads it and resumes whatever is
//! still paused ([`ProcessControl::recover_after_restart`]).

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use homedeck_core::time::unix_timestamp_now;
use homedeck_core::{LogEvent, LogLevel, ProgressEvent};
use homedeck_engine::LogSink;
use homedeck_security::patterns::keyword::redacted_line;
use homedeck_system::{
    ActionError, PriorityLevel, ProcessAction, ProcessIdentity, VerifiedTarget, is_running,
    list_processes, process_tree, verify_target,
};
use serde::Serialize;

use journal::{Journal, JournalEntry, Loaded};

use crate::error::{OS_ERROR_CODE, ProcessCommandError};

use super::ProcessResult;

pub mod journal;

/// The refusal to pause a process homedeck has already paused: on Windows suspensions
/// are counted, and a second one would outlive the single resume homedeck owes it.
pub const ALREADY_SUSPENDED: &str = "already_suspended";
/// The refusal to resume a process homedeck did not pause ([`ResumePolicy::OwnOnly`]).
pub const NOT_SUSPENDED: &str = "not_suspended";

/// The identifier process actions carry in the activity log, where an export has its run.
const LOG_RUN_ID: &str = "system";
const UNKNOWN_NAME: &str = "unknown";
const EXIT_RESUME: &str = "resume_on_exit";
const START_RESUME: &str = "resume_on_start";
const KILL_TREE: &str = "kill_tree";

/// Whether a process homedeck did not pause may be resumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumePolicy {
    /// Windows: resuming removes one suspension from every thread, whoever placed it, so
    /// on a process homedeck did not pause it would undo a debugger's work, or the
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
    /// Unix seconds, UTC; set while `suspended`.
    suspended_at: Option<i64>,
    lowered: bool,
    /// The priority before homedeck lowered it; absent when that changed nothing.
    original_priority: Option<PriorityLevel>,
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

    fn is_lowered(&self, identity: ProcessIdentity) -> bool {
        self.processes
            .get(&identity)
            .is_some_and(|changes| changes.lowered)
    }

    fn original_priority(&self, identity: ProcessIdentity) -> Option<PriorityLevel> {
        self.processes
            .get(&identity)
            .and_then(|changes| changes.original_priority)
    }

    /// Keeps the first priority recorded: a second lowering must not replace it with the
    /// lowered one.
    fn remember_priority(&mut self, identity: ProcessIdentity, original: PriorityLevel) {
        if let Some(changes) = self.processes.get_mut(&identity) {
            changes.original_priority.get_or_insert(original);
        }
    }

    fn suspended(&self) -> Vec<(ProcessIdentity, String)> {
        self.processes
            .iter()
            .filter(|(_, changes)| changes.suspended)
            .map(|(&identity, changes)| (identity, changes.name.clone()))
            .collect()
    }

    /// Adds a pause recorded by an earlier run of the application.
    fn inherit(&mut self, entry: &JournalEntry) -> Option<ProcessIdentity> {
        let identity = ProcessIdentity {
            pid: entry.pid,
            started_at_ms: entry.started_at_ms,
        };
        if self.is_suspended(identity) {
            return None;
        }
        self.note(identity, ProcessAction::Suspend, &entry.name);
        if let Some(changes) = self.processes.get_mut(&identity) {
            changes.suspended_at = Some(entry.suspended_at_unix_s);
        }
        Some(identity)
    }

    fn journal_entries(&self) -> Vec<JournalEntry> {
        let mut entries: Vec<JournalEntry> = self
            .processes
            .iter()
            .filter(|(_, changes)| changes.suspended)
            .map(|(identity, changes)| {
                JournalEntry::new(
                    identity.pid,
                    identity.started_at_ms,
                    &redacted_line(&changes.name),
                    changes.suspended_at.unwrap_or_default(),
                )
            })
            .collect();
        entries.sort_by_key(|entry| (entry.pid, entry.started_at_ms));
        entries
    }

    /// Records an action the operating system accepted.
    fn note(&mut self, identity: ProcessIdentity, action: ProcessAction, name: &str) {
        let changes = self.processes.entry(identity).or_insert_with(|| Changes {
            name: name.to_string(),
            suspended: false,
            suspended_at: None,
            lowered: false,
            original_priority: None,
        });
        match action {
            ProcessAction::Suspend => {
                changes.suspended = true;
                changes.suspended_at = Some(unix_timestamp_now());
            }
            ProcessAction::Resume => {
                changes.suspended = false;
                changes.suspended_at = None;
            }
            ProcessAction::LowerPriority => changes.lowered = true,
            ProcessAction::RestorePriority => {
                changes.lowered = false;
                changes.original_priority = None;
            }
            ProcessAction::RequestClose => {}
            // The process is going away, and everything noted about it with it.
            ProcessAction::Kill => {
                changes.suspended = false;
                changes.suspended_at = None;
                changes.lowered = false;
                changes.original_priority = None;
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
    journal: Option<Journal>,
}

impl Default for ProcessControl {
    fn default() -> Self {
        let control = Self::new(ResumePolicy::of_host(), crate::commands::open_activity_log);
        match homedeck_core::AppPaths::resolve() {
            Ok(paths) => control.with_journal(Journal::in_dir(paths.data_dir())),
            Err(_) => control,
        }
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
            journal: None,
        }
    }

    /// Keeps a copy of what is paused in `journal`, so that a later run can resume it.
    #[must_use]
    pub fn with_journal(mut self, journal: Journal) -> Self {
        self.journal = Some(journal);
        self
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
        let name = target.name().to_string();
        // Held across the action and the note, so that two pauses cannot both pass the
        // check, and the exit cleanup cannot miss one that is under way.
        let mut ledger = self.lock();
        self.refusal(&ledger, identity, action)?;
        let performed = match (action, ledger.original_priority(identity)) {
            (ProcessAction::RestorePriority, Some(original)) => target.perform_restoring(original),
            _ => target.perform(),
        };
        let outcome = match performed {
            Ok(outcome) => outcome,
            Err(error) => {
                self.keep_partial_suspend(&mut ledger, identity, action, &name, &error);
                return Err(error.into());
            }
        };
        let changed_nothing = action == ProcessAction::LowerPriority
            && outcome.previous_priority.is_none()
            && !ledger.is_lowered(identity);
        if !changed_nothing {
            ledger.note(identity, action, &outcome.name);
        }
        if let Some(original) = outcome.previous_priority {
            ledger.remember_priority(identity, original);
        }
        if matches!(
            action,
            ProcessAction::Suspend | ProcessAction::Resume | ProcessAction::Kill
        ) {
            self.persist(&ledger);
        }
        Ok(ProcessActionReport {
            pid: outcome.pid,
            action: outcome.action,
            name: outcome.name,
        })
    }

    /// Threads that could not be resumed after a failed pause are still paused, and
    /// nothing else will say so: the exit cleanup and the next start must try again.
    fn keep_partial_suspend(
        &self,
        ledger: &mut Ledger,
        identity: ProcessIdentity,
        action: ProcessAction,
        name: &str,
        error: &ActionError,
    ) {
        if action == ProcessAction::Suspend && error.left_suspended() {
            ledger.note(identity, action, name);
            self.persist(ledger);
        }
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
                "homedeck is closing and will not pause another process",
            )),
            ProcessAction::Suspend if suspended => Err(ProcessCommandError::new(
                ALREADY_SUSPENDED,
                format!("homedeck has already paused process {pid}"),
            )),
            ProcessAction::Resume if !suspended && self.policy == ResumePolicy::OwnOnly => {
                Err(ProcessCommandError::new(
                    NOT_SUSPENDED,
                    format!(
                        "homedeck did not pause process {pid} and will not resume it: that \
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

    /// What homedeck changed and has not undone, ordered by pid. Processes that have
    /// exited are forgotten here.
    pub fn managed(&self) -> Vec<ManagedProcess> {
        let mut ledger = self.lock();
        let paused = ledger.suspended().len();
        ledger.processes.retain(|&identity, _| is_running(identity));
        if ledger.suspended().len() != paused {
            self.persist(&ledger);
        }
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

    /// Resumes everything homedeck paused, and stops it pausing anything else. Returns
    /// what could not be resumed; those stay noted, so a later call tries them again.
    ///
    /// Safe to call more than once, which the shutdown paths do.
    pub fn resume_all_suspended(&self) -> Vec<ProcessFailure> {
        let mut ledger = self.lock();
        ledger.closed = true;
        let suspended = ledger.suspended();
        self.resume_listed(&mut ledger, suspended, EXIT_RESUME)
    }

    /// Reads the journal an earlier run left, and resumes each process in it that still
    /// exists with the start time it had then, through the same checks as any other
    /// action. Entries for processes that have gone, or whose pid now belongs to another,
    /// are dropped. A journal that cannot be read is renamed and the application starts
    /// regardless.
    ///
    /// Resumes automatically rather than asking: the user did not choose to leave these
    /// frozen, there is nothing the interface could offer except the same resume, and the
    /// activity log says what was done.
    pub fn recover_after_restart(&self) -> Vec<ProcessFailure> {
        let Some(journal) = &self.journal else {
            return Vec::new();
        };
        let mut ledger = self.lock();
        let entries = match journal.read() {
            Loaded::Entries(entries) => entries,
            Loaded::Unreadable { reason, set_aside } => {
                let kept = set_aside.map_or_else(
                    || "and could not be moved aside".to_string(),
                    |path| format!("and was kept as {}", homedeck_core::display_path(&path)),
                );
                self.record_note(
                    LogLevel::Warn,
                    &format!("{} was not used: {reason}, {kept}", journal::FILE_NAME),
                );
                return Vec::new();
            }
        };
        let inherited: Vec<(ProcessIdentity, String)> = entries
            .iter()
            .filter_map(|entry| Some((ledger.inherit(entry)?, entry.name.clone())))
            .collect();
        self.resume_listed(&mut ledger, inherited, START_RESUME)
    }

    /// Resumes `targets`, which are in the ledger, noting and logging each outcome and
    /// rewriting the journal at the end.
    fn resume_listed(
        &self,
        ledger: &mut Ledger,
        targets: Vec<(ProcessIdentity, String)>,
        what: &str,
    ) -> Vec<ProcessFailure> {
        let mut failures = Vec::new();
        let any = !targets.is_empty();
        for (identity, name) in targets {
            let resumed =
                verify_target(identity, ProcessAction::Resume).and_then(VerifiedTarget::perform);
            match resumed {
                Ok(_) => {
                    ledger.note(identity, ProcessAction::Resume, &name);
                    self.record(what, identity.pid, &name, None);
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
                    self.record(what, identity.pid, &name, Some(&failure));
                    if !gone {
                        failures.push(ProcessFailure::new(identity.pid, failure));
                    }
                }
            }
        }
        if any {
            self.persist(ledger);
        }
        failures
    }

    /// Rewrites the journal from the ledger. A journal that cannot be written costs the
    /// next start its safety net and nothing else, so it is logged, not raised.
    fn persist(&self, ledger: &Ledger) {
        let Some(journal) = &self.journal else {
            return;
        };
        if let Err(error) = journal.write(&ledger.journal_entries()) {
            self.record_note(
                LogLevel::Warn,
                &format!("{} could not be written: {error}", journal::FILE_NAME),
            );
        }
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

    /// A line about the bookkeeping itself, not about one process.
    fn record_note(&self, level: LogLevel, text: &str) {
        let Some(sink) = (self.activity_log)() else {
            return;
        };
        let message = format!("process journal: {text}");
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
