//! The bookkeeping and the log, without a process to act on. What happens to real
//! processes is covered by `tests/process_control.rs`.

use std::path::Path;

use super::*;

const TARGET: ProcessIdentity = ProcessIdentity {
    pid: 900,
    started_at_ms: 1_000,
};

fn logging_to(directory: &Path, policy: ResumePolicy) -> ProcessControl {
    let directory = directory.to_path_buf();
    ProcessControl::new(policy, move || LogSink::open(&directory, 1, 7, 10).ok())
}

fn log_text(directory: &Path) -> String {
    std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect()
}

fn state(ledger: &Ledger) -> Option<(bool, bool)> {
    ledger
        .processes
        .get(&TARGET)
        .map(|changes| (changes.suspended, changes.lowered))
}

#[test]
fn the_ledger_follows_each_change_and_forgets_a_process_with_none_left() {
    use ProcessAction::*;
    let mut ledger = Ledger::default();
    let steps = [
        (Suspend, Some((true, false))),
        (LowerPriority, Some((true, true))),
        (RequestClose, Some((true, true))),
        (Resume, Some((false, true))),
        (RestorePriority, None),
        (Resume, None),
        (RequestClose, None),
        (Suspend, Some((true, false))),
        (Kill, None),
    ];
    for (action, expected) in steps {
        ledger.note(TARGET, action, "p");
        assert_eq!(state(&ledger), expected, "after {action:?}");
    }
}

#[test]
fn a_note_is_about_one_start_time_only() {
    let mut ledger = Ledger::default();
    ledger.note(TARGET, ProcessAction::Suspend, "p");
    let reused = ProcessIdentity {
        started_at_ms: TARGET.started_at_ms + 1,
        ..TARGET
    };
    assert!(ledger.is_suspended(TARGET));
    assert!(!ledger.is_suspended(reused));
}

#[test]
fn a_second_pause_is_refused_under_either_policy() {
    for policy in [ResumePolicy::OwnOnly, ResumePolicy::Any] {
        let control = ProcessControl::new(policy, || None);
        let mut ledger = Ledger::default();
        control
            .refusal(&ledger, TARGET, ProcessAction::Suspend)
            .unwrap();
        ledger.note(TARGET, ProcessAction::Suspend, "p");
        let refused = control
            .refusal(&ledger, TARGET, ProcessAction::Suspend)
            .unwrap_err();
        assert_eq!(refused.code, ALREADY_SUSPENDED);
        control
            .refusal(&ledger, TARGET, ProcessAction::Resume)
            .unwrap();
    }
}

#[test]
fn resuming_what_codepack_did_not_pause_depends_on_the_platform_policy() {
    let ledger = Ledger::default();
    let strict = ProcessControl::new(ResumePolicy::OwnOnly, || None);
    let refused = strict
        .refusal(&ledger, TARGET, ProcessAction::Resume)
        .unwrap_err();
    assert_eq!(refused.code, NOT_SUSPENDED);
    assert!(
        refused.message.contains("did not pause"),
        "{}",
        refused.message
    );

    let lenient = ProcessControl::new(ResumePolicy::Any, || None);
    lenient
        .refusal(&ledger, TARGET, ProcessAction::Resume)
        .unwrap();

    assert_eq!(
        ResumePolicy::of_host() == ResumePolicy::OwnOnly,
        cfg!(windows)
    );
}

#[test]
fn after_the_exit_cleanup_nothing_is_paused_again_but_the_rest_still_works() {
    let control = ProcessControl::new(ResumePolicy::Any, || None);
    assert!(control.resume_all_suspended().is_empty());
    let ledger = control.lock();
    let refused = control
        .refusal(&ledger, TARGET, ProcessAction::Suspend)
        .unwrap_err();
    assert_eq!(refused.code, OS_ERROR_CODE);
    for action in [ProcessAction::Kill, ProcessAction::Resume] {
        control.refusal(&ledger, TARGET, action).unwrap();
    }
}

#[test]
fn every_label_is_the_wire_spelling() {
    use ProcessAction::*;
    for action in [
        LowerPriority,
        RestorePriority,
        Suspend,
        Resume,
        RequestClose,
        Kill,
    ] {
        assert_eq!(serde_json::to_value(action).unwrap(), action_label(action));
    }
}

#[test]
fn a_log_line_names_what_whom_and_how_it_ended() {
    let directory = tempfile::tempdir().unwrap();
    let control = logging_to(directory.path(), ResumePolicy::Any);
    control.record("suspend", 41, "worker", None);
    control.record(
        "kill",
        42,
        "other",
        Some(&ProcessCommandError::new("protected", "it is protected")),
    );

    let text = log_text(directory.path());
    assert!(
        text.contains("process suspend: pid 41, name \"worker\", outcome ok"),
        "{text}"
    );
    assert!(
        text.contains(
            "process kill: pid 42, name \"other\", outcome failed (protected: it is protected)"
        ),
        "{text}"
    );
    assert!(text.contains("run=system"), "{text}");
}

#[test]
fn a_secret_shaped_name_is_redacted_and_a_line_break_cannot_forge_an_entry() {
    let directory = tempfile::tempdir().unwrap();
    let control = logging_to(directory.path(), ResumePolicy::Any);
    control.record("kill", 7, "API_KEY=sk-not-a-real-value-123456", None);
    control.record("kill", 8, "first\nsecond", None);

    let text = log_text(directory.path());
    assert!(!text.contains("sk-not-a-real-value-123456"), "{text}");
    assert!(text.contains("<REDACTED>"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn a_refused_action_changes_nothing_and_is_logged() {
    let directory = tempfile::tempdir().unwrap();
    let control = logging_to(directory.path(), ResumePolicy::Any);
    // Pid 0 is reserved on every platform and refused before anything is opened.
    let reserved = ProcessIdentity {
        pid: 0,
        started_at_ms: 1,
    };
    let refused = control
        .perform(reserved, ProcessAction::Suspend)
        .unwrap_err();
    assert_eq!(refused.code, "protected");
    assert!(control.managed().is_empty());
    let text = log_text(directory.path());
    assert!(text.contains("process suspend: pid 0"), "{text}");
    assert!(text.contains("outcome failed (protected:"), "{text}");
}
