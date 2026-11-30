//! The shell's process control against the real operating system. Every process acted on
//! here was spawned by the test acting on it, and the activity log is a temporary one.

mod support;

use std::path::Path;
use std::sync::Arc;

use homedeck_desktop::commands::process::control::journal::{Journal, JournalEntry, Loaded};
use homedeck_desktop::commands::process::{
    ALREADY_SUSPENDED, ManagedProcess, NOT_SUSPENDED, ProcessControl, ResumePolicy,
};
use homedeck_desktop::shutdown;
use homedeck_desktop::state::AppState;
use homedeck_engine::LogSink;
use homedeck_system::{ProcessAction, ProcessIdentity, is_running};
use support::{ACTIONS, Helpers, act_directly, entry, eventually, identity_of};

/// Under root or an elevated administrator every action is refused, which is the correct
/// behaviour there: asserts exactly that and returns `true`, so the test, which expects
/// the actions to work, stops. Returns `false` at once otherwise.
fn refused_because_elevated() -> bool {
    if !homedeck_system::is_elevated() {
        return false;
    }
    let fixture = fixture(ResumePolicy::of_host());
    let (_helpers, identity) = Helpers::detached("sleep");
    for action in ACTIONS {
        assert_eq!(
            code(&fixture.control, identity, action),
            "elevated",
            "{action:?}"
        );
    }
    assert!(is_running(identity), "a refused action must not act");
    true
}

#[test]
fn helper_process() {
    support::run_helper_if_asked();
}

struct Fixture {
    control: ProcessControl,
    log: tempfile::TempDir,
}

fn control_logging_to(directory: &Path, policy: ResumePolicy) -> ProcessControl {
    let directory = directory.to_path_buf();
    ProcessControl::new(policy, move || LogSink::open(&directory, 1, 7, 10).ok())
}

fn fixture(policy: ResumePolicy) -> Fixture {
    let log = tempfile::tempdir().unwrap();
    Fixture {
        control: control_logging_to(log.path(), policy),
        log,
    }
}

fn log_text(directory: &Path) -> String {
    std::fs::read_dir(directory)
        .unwrap()
        .map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap())
        .collect()
}

fn managed(identity: ProcessIdentity, suspended: bool, lowered: bool) -> ManagedProcess {
    ManagedProcess {
        pid: identity.pid,
        started_at_ms: identity.started_at_ms,
        suspended,
        lowered,
    }
}

fn code(control: &ProcessControl, identity: ProcessIdentity, action: ProcessAction) -> String {
    match control.perform(identity, action) {
        Ok(report) => panic!("{report:?} must have been refused"),
        Err(error) => error.code,
    }
}

#[test]
fn closing_the_application_resumes_what_it_paused_and_pauses_nothing_more() {
    if refused_because_elevated() {
        return;
    }
    let log = tempfile::tempdir().unwrap();
    let state = AppState {
        processes: Arc::new(control_logging_to(log.path(), ResumePolicy::of_host())),
        ..AppState::default()
    };
    let (mut helpers, identity) = Helpers::detached("tick");
    helpers.wait_for("tick");

    let report = state
        .processes
        .perform(identity, ProcessAction::Suspend)
        .unwrap();
    assert_eq!(report.pid, identity.pid);
    assert_eq!(report.action, ProcessAction::Suspend);
    assert!(report.name.starts_with("process_control"), "{report:?}");
    helpers.assert_frozen();
    assert_eq!(state.processes.managed(), [managed(identity, true, false)]);

    // What the window being destroyed, the tray's Quit and `RunEvent::Exit` each call.
    shutdown::release(&state);

    helpers.assert_ticking();
    assert!(state.processes.managed().is_empty());
    assert_eq!(
        code(&state.processes, identity, ProcessAction::Suspend),
        "os"
    );
    helpers.assert_ticking();
    // The other exit paths fire afterwards.
    shutdown::release(&state);
    assert!(state.processes.resume_all_suspended().is_empty());

    let text = log_text(log.path());
    let pid = identity.pid;
    for expected in [
        format!("process suspend: pid {pid}, name \"process_control"),
        format!("process resume_on_exit: pid {pid}, name \"process_control"),
    ] {
        assert!(text.contains(&expected), "{expected}\n{text}");
    }
    assert!(text.contains("outcome ok"), "{text}");
    assert!(text.contains("outcome failed (os:"), "{text}");
}

#[test]
fn every_paused_process_is_resumed_on_exit() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::of_host());
    let (mut first, first_identity) = Helpers::detached("tick");
    let (mut second, second_identity) = Helpers::detached("tick");
    for identity in [first_identity, second_identity] {
        fixture
            .control
            .perform(identity, ProcessAction::Suspend)
            .unwrap();
    }
    first.assert_frozen();
    second.assert_frozen();

    assert!(fixture.control.resume_all_suspended().is_empty());

    first.assert_ticking();
    second.assert_ticking();
}

#[test]
fn a_protected_process_is_refused_and_left_alone() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::of_host());
    // A direct child of this process is part of "homedeck's own" family.
    let (_helpers, mut child) = Helpers::direct_child("sleep");
    let identity = identity_of(&entry(child.id()).unwrap());

    for action in ACTIONS {
        assert_eq!(
            code(&fixture.control, identity, action),
            "protected",
            "{action:?}"
        );
    }
    let tree = fixture.control.kill_tree(identity).unwrap_err();
    assert_eq!(tree.code, "protected");
    assert!(child.try_wait().unwrap().is_none(), "the child was touched");
    assert!(fixture.control.managed().is_empty());
    let text = log_text(fixture.log.path());
    assert!(text.contains("process kill_tree:"), "{text}");
    assert!(text.contains("outcome failed (protected:"), "{text}");

    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn a_wrong_start_time_is_refused_as_a_changed_identity() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::of_host());
    let (mut helpers, identity) = Helpers::detached("tick");
    let stale = ProcessIdentity {
        started_at_ms: identity.started_at_ms + 1,
        ..identity
    };

    for action in ACTIONS {
        assert_eq!(
            code(&fixture.control, stale, action),
            "identity_changed",
            "{action:?}"
        );
    }
    let tree = fixture.control.kill_tree(stale).unwrap_err();
    assert_eq!(tree.code, "identity_changed");
    assert!(fixture.control.managed().is_empty());
    helpers.assert_ticking();
}

#[test]
fn a_second_pause_is_refused_and_one_resume_is_enough() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::of_host());
    let (mut helpers, identity) = Helpers::detached("tick");
    let control = &fixture.control;

    control.perform(identity, ProcessAction::Suspend).unwrap();
    assert_eq!(
        code(control, identity, ProcessAction::Suspend),
        ALREADY_SUSPENDED
    );
    helpers.assert_frozen();
    control.perform(identity, ProcessAction::Resume).unwrap();
    helpers.assert_ticking();
    assert!(control.managed().is_empty());

    // Resumed, it may be paused again.
    control.perform(identity, ProcessAction::Suspend).unwrap();
    control.perform(identity, ProcessAction::Resume).unwrap();
    helpers.assert_ticking();
}

#[test]
fn simultaneous_pauses_add_exactly_one_suspension() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::of_host());
    let (mut helpers, identity) = Helpers::detached("tick");
    let control = &fixture.control;

    let outcomes: Vec<Result<(), String>> = std::thread::scope(|scope| {
        let attempts: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(move || {
                    control
                        .perform(identity, ProcessAction::Suspend)
                        .map(|_| ())
                        .map_err(|error| error.code)
                })
            })
            .collect();
        attempts
            .into_iter()
            .map(|attempt| attempt.join().unwrap())
            .collect()
    });

    assert_eq!(
        outcomes.iter().filter(|outcome| outcome.is_ok()).count(),
        1,
        "{outcomes:?}"
    );
    assert!(
        outcomes
            .iter()
            .filter_map(|outcome| outcome.as_ref().err())
            .all(|code| code == ALREADY_SUSPENDED),
        "{outcomes:?}"
    );
    control.perform(identity, ProcessAction::Resume).unwrap();
    helpers.assert_ticking();
}

#[test]
fn under_the_strict_policy_somebody_elses_pause_is_not_undone() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::OwnOnly);
    let (mut helpers, identity) = Helpers::detached("tick");
    act_directly(identity, ProcessAction::Suspend);
    helpers.assert_frozen();

    assert_eq!(
        code(&fixture.control, identity, ProcessAction::Resume),
        NOT_SUSPENDED
    );
    // Neither does the exit cleanup touch it.
    assert!(fixture.control.resume_all_suspended().is_empty());
    helpers.assert_frozen();

    act_directly(identity, ProcessAction::Resume);
    helpers.assert_ticking();
}

#[cfg(unix)]
#[test]
fn under_the_lenient_policy_a_stopped_process_can_be_continued() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::Any);
    let (mut helpers, identity) = Helpers::detached("tick");
    act_directly(identity, ProcessAction::Suspend);
    helpers.assert_frozen();

    fixture
        .control
        .perform(identity, ProcessAction::Resume)
        .unwrap();
    helpers.assert_ticking();
}

#[test]
fn priority_changes_are_noted_only_when_the_system_accepts_them() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::of_host());
    let (_helpers, identity) = Helpers::detached("sleep");
    let control = &fixture.control;

    control
        .perform(identity, ProcessAction::LowerPriority)
        .unwrap();
    assert_eq!(control.managed(), [managed(identity, false, true)]);
    control.perform(identity, ProcessAction::Suspend).unwrap();
    assert_eq!(control.managed(), [managed(identity, true, true)]);
    control.perform(identity, ProcessAction::Resume).unwrap();
    assert_eq!(control.managed(), [managed(identity, false, true)]);

    match control.perform(identity, ProcessAction::RestorePriority) {
        Ok(_) => assert!(control.managed().is_empty()),
        // Linux and macOS refuse to raise a priority without privilege.
        Err(error) => {
            assert_eq!(
                (cfg!(unix), error.code.as_str()),
                (true, "access_denied"),
                "{error}"
            );
            assert_eq!(control.managed(), [managed(identity, false, true)]);
        }
    }
}

#[test]
fn killing_a_paused_process_forgets_it() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::of_host());
    let (_helpers, identity) = Helpers::detached("sleep");
    let control = &fixture.control;
    control.perform(identity, ProcessAction::Suspend).unwrap();

    control.perform(identity, ProcessAction::Kill).unwrap();

    assert!(control.managed().is_empty());
    eventually("the process is gone", || !is_running(identity));
    assert_eq!(code(control, identity, ProcessAction::Kill), "not_found");
    assert!(control.resume_all_suspended().is_empty());
}

#[test]
fn a_paused_process_that_exits_by_other_means_is_forgotten() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::of_host());
    let (_first, listed) = Helpers::detached("sleep");
    let (_second, at_exit) = Helpers::detached("sleep");
    let control = &fixture.control;
    for identity in [listed, at_exit] {
        control.perform(identity, ProcessAction::Suspend).unwrap();
    }

    act_directly(listed, ProcessAction::Kill);
    eventually("the first is gone", || !is_running(listed));
    assert_eq!(control.managed(), [managed(at_exit, true, false)]);

    act_directly(at_exit, ProcessAction::Kill);
    eventually("the second is gone", || !is_running(at_exit));
    // Gone is not a failure to resume.
    assert!(control.resume_all_suspended().is_empty());
    assert!(control.managed().is_empty());
}

#[test]
fn a_tree_is_ended_descendants_first() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::of_host());
    let (mut helpers, root) = Helpers::detached("tree");
    let leaf = helpers.adopt_ready();

    let report = fixture.control.kill_tree(root).unwrap();

    assert_eq!(report.killed.last(), Some(&root.pid), "{report:?}");
    assert!(report.killed.contains(&leaf.pid), "{report:?}");
    // A console host the OS adds under a helper may leave on its own.
    assert!(
        report.failed.iter().all(|failure| {
            failure.code == "not_found" && ![root.pid, leaf.pid].contains(&failure.pid)
        }),
        "{report:?}"
    );
    eventually("the tree is gone", || {
        !is_running(root) && !is_running(leaf)
    });
    let json = serde_json::to_value(&report).unwrap();
    assert!(json["killed"].is_array() && json["failed"].is_array());
}

#[test]
fn a_target_that_cannot_be_ended_is_reported_and_does_not_stop_the_rest() {
    if refused_because_elevated() {
        return;
    }
    let fixture = fixture(ResumePolicy::of_host());
    let (_first_helpers, first) = Helpers::detached("sleep");
    let (_child_helpers, mut child) = Helpers::direct_child("sleep");
    let own = identity_of(&entry(child.id()).unwrap());
    let (_last_helpers, last) = Helpers::detached("sleep");
    let stale = ProcessIdentity {
        started_at_ms: first.started_at_ms + 1,
        ..first
    };

    let report = fixture.control.kill_all(vec![stale, own, last]);

    assert_eq!(report.killed, [last.pid]);
    let failures: Vec<(u32, &str)> = report
        .failed
        .iter()
        .map(|failure| (failure.pid, failure.code.as_str()))
        .collect();
    assert_eq!(
        failures,
        [(first.pid, "identity_changed"), (own.pid, "protected")]
    );
    assert!(report.failed.iter().all(|f| !f.message.is_empty()));
    assert!(is_running(first));
    assert!(child.try_wait().unwrap().is_none());
    eventually("the last target is gone", || !is_running(last));

    child.kill().unwrap();
    child.wait().unwrap();
}

fn control_with_journal(log: &Path, journal: &Path) -> ProcessControl {
    control_logging_to(log, ResumePolicy::of_host()).with_journal(Journal::in_dir(journal))
}

fn journal_entries(journal: &Path) -> Vec<JournalEntry> {
    match Journal::in_dir(journal).read() {
        Loaded::Entries(entries) => entries,
        Loaded::Unreadable { reason, .. } => panic!("{reason}"),
    }
}

#[test]
fn a_pause_left_by_a_run_that_never_cleaned_up_is_lifted_by_the_next_start() {
    if refused_because_elevated() {
        return;
    }
    let log = tempfile::tempdir().unwrap();
    let journal = tempfile::tempdir().unwrap();
    let (mut helpers, identity) = Helpers::detached("tick");
    helpers.wait_for("tick");

    let crashed = control_with_journal(log.path(), journal.path());
    crashed.perform(identity, ProcessAction::Suspend).unwrap();
    helpers.assert_frozen();
    let recorded = journal_entries(journal.path());
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(
        (recorded[0].pid, recorded[0].started_at_ms),
        (identity.pid, identity.started_at_ms)
    );
    // Dropped without `resume_all_suspended`: what a crash, a forced kill or a logoff does.
    drop(crashed);
    helpers.assert_frozen();

    let restarted = control_with_journal(log.path(), journal.path());
    assert!(restarted.recover_after_restart().is_empty());

    helpers.assert_ticking();
    assert!(journal_entries(journal.path()).is_empty());
    assert!(restarted.managed().is_empty());
    let text = log_text(log.path());
    assert!(
        text.contains(&format!(
            "process resume_on_start: pid {}, name \"process_control",
            identity.pid
        )),
        "{text}"
    );
}

#[test]
fn a_journal_entry_whose_pid_now_belongs_to_another_process_is_dropped_untouched() {
    if refused_because_elevated() {
        return;
    }
    let log = tempfile::tempdir().unwrap();
    let journal = tempfile::tempdir().unwrap();
    let (mut helpers, identity) = Helpers::detached("tick");
    let reused = JournalEntry::new(
        identity.pid,
        identity.started_at_ms + 1,
        "an earlier owner",
        1,
    );
    Journal::in_dir(journal.path()).write(&[reused]).unwrap();
    helpers.wait_for("tick");

    let control = control_with_journal(log.path(), journal.path());
    assert!(control.recover_after_restart().is_empty());

    helpers.assert_ticking();
    assert!(journal_entries(journal.path()).is_empty());
    let text = log_text(log.path());
    assert!(text.contains("outcome failed (identity_changed"), "{text}");
}

#[test]
fn the_journal_is_emptied_when_the_application_resumes_what_it_paused() {
    if refused_because_elevated() {
        return;
    }
    let log = tempfile::tempdir().unwrap();
    let journal = tempfile::tempdir().unwrap();
    let (mut helpers, identity) = Helpers::detached("tick");
    let control = control_with_journal(log.path(), journal.path());

    control.perform(identity, ProcessAction::Suspend).unwrap();
    assert_eq!(journal_entries(journal.path()).len(), 1);
    control.resume_all_suspended();

    helpers.assert_ticking();
    assert!(journal_entries(journal.path()).is_empty());
}

#[test]
fn lowering_what_is_already_low_records_nothing_to_undo() {
    if refused_because_elevated() {
        return;
    }
    let first = fixture(ResumePolicy::of_host());
    let (_helpers, identity) = Helpers::detached("sleep");
    first
        .control
        .perform(identity, ProcessAction::LowerPriority)
        .unwrap();
    // A second application instance, or a restart: it has no memory of the first change.
    let later = fixture(ResumePolicy::of_host());
    later
        .control
        .perform(identity, ProcessAction::LowerPriority)
        .unwrap();
    assert!(later.control.managed().is_empty());
}

#[cfg(windows)]
mod windows_priority {
    use std::process::Command;

    use super::*;

    fn class(identity: ProcessIdentity) -> String {
        let script = format!("(Get-Process -Id {}).PriorityClass", identity.pid);
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .unwrap();
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    fn set_class(identity: ProcessIdentity, class: &str) {
        let script = format!(
            "(Get-Process -Id {}).PriorityClass = '{class}'",
            identity.pid
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    fn restoring_puts_back_the_priority_the_process_had_not_normal() {
        if refused_because_elevated() {
            return;
        }
        let fixture = fixture(ResumePolicy::of_host());
        let (_helpers, identity) = Helpers::detached("sleep");
        set_class(identity, "AboveNormal");
        assert_eq!(class(identity), "AboveNormal");

        fixture
            .control
            .perform(identity, ProcessAction::LowerPriority)
            .unwrap();
        assert_eq!(class(identity), "BelowNormal");
        fixture
            .control
            .perform(identity, ProcessAction::RestorePriority)
            .unwrap();

        assert_eq!(class(identity), "AboveNormal");
        assert!(fixture.control.managed().is_empty());
    }
}
