//! The bookkeeping and the log, without a process to act on. What happens to real
//! processes is covered by `tests/process_control.rs`.

use std::path::Path;

use super::*;
use journal::Journal;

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
fn resuming_what_homedeck_did_not_pause_depends_on_the_platform_policy() {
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
    // Run as administrator, as on a hosted Windows runner, elevation is refused first.
    let code = if homedeck_system::is_elevated() {
        "elevated"
    } else {
        "protected"
    };
    assert_eq!(refused.code, code);
    assert!(control.managed().is_empty());
    let text = log_text(directory.path());
    assert!(text.contains("process suspend: pid 0"), "{text}");
    assert!(text.contains(&format!("outcome failed ({code}:")), "{text}");
}

fn with_journal(directory: &Path, policy: ResumePolicy) -> ProcessControl {
    ProcessControl::new(policy, || None).with_journal(Journal::in_dir(directory))
}

fn journal_pids(directory: &Path) -> Vec<u32> {
    match Journal::in_dir(directory).read() {
        Loaded::Entries(entries) => entries.iter().map(|entry| entry.pid).collect(),
        Loaded::Unreadable { reason, .. } => panic!("{reason}"),
    }
}

#[test]
fn the_journal_follows_the_pauses_in_the_ledger() {
    let directory = tempfile::tempdir().unwrap();
    let control = with_journal(directory.path(), ResumePolicy::Any);
    let mut ledger = Ledger::default();

    ledger.note(TARGET, ProcessAction::Suspend, "worker");
    ledger.note(TARGET, ProcessAction::LowerPriority, "worker");
    control.persist(&ledger);
    let Loaded::Entries(entries) = Journal::in_dir(directory.path()).read() else {
        panic!("the journal must be readable");
    };
    assert_eq!(entries.len(), 1);
    assert_eq!(
        (
            entries[0].pid,
            entries[0].started_at_ms,
            entries[0].name.as_str()
        ),
        (TARGET.pid, TARGET.started_at_ms, "worker")
    );
    assert!(entries[0].suspended_at.ends_with('Z'), "{entries:?}");
    assert!(
        entries[0].suspended_at_unix_s > 1_700_000_000,
        "{entries:?}"
    );

    ledger.note(TARGET, ProcessAction::Resume, "worker");
    control.persist(&ledger);
    assert!(journal_pids(directory.path()).is_empty());
}

#[test]
fn a_pause_that_could_not_be_undone_is_kept_so_that_exit_and_the_next_start_retry_it() {
    let directory = tempfile::tempdir().unwrap();
    let control = with_journal(directory.path(), ResumePolicy::OwnOnly);
    let mut ledger = Ledger::default();
    let stuck = ActionError::LeftSuspended {
        call: "rolling back a partial suspend",
        source: std::io::Error::other("refused"),
    };
    let plain = ActionError::Os {
        call: "suspending every thread",
        source: std::io::Error::other("refused"),
    };

    control.keep_partial_suspend(&mut ledger, TARGET, ProcessAction::Suspend, "p", &plain);
    assert!(!ledger.is_suspended(TARGET));
    assert!(!directory.path().join(journal::FILE_NAME).exists());

    control.keep_partial_suspend(&mut ledger, TARGET, ProcessAction::Suspend, "p", &stuck);
    assert!(ledger.is_suspended(TARGET));
    assert_eq!(journal_pids(directory.path()), [TARGET.pid]);
    control
        .refusal(&ledger, TARGET, ProcessAction::Resume)
        .unwrap();
}

#[test]
fn the_first_priority_recorded_is_the_one_kept_and_a_restore_forgets_it() {
    let mut ledger = Ledger::default();
    ledger.note(TARGET, ProcessAction::LowerPriority, "p");
    ledger.remember_priority(TARGET, PriorityLevel(0x8000));
    ledger.remember_priority(TARGET, PriorityLevel(0x4000));
    assert_eq!(
        ledger.original_priority(TARGET),
        Some(PriorityLevel(0x8000))
    );
    ledger.note(TARGET, ProcessAction::RestorePriority, "p");
    assert_eq!(ledger.original_priority(TARGET), None);
    assert!(!ledger.is_lowered(TARGET));
}

#[test]
fn an_unreadable_journal_is_set_aside_and_the_application_starts() {
    let journal_dir = tempfile::tempdir().unwrap();
    let log_dir = tempfile::tempdir().unwrap();
    let path = journal_dir.path().join(journal::FILE_NAME);
    std::fs::write(&path, "{ this is not json").unwrap();
    let directory = log_dir.path().to_path_buf();
    let control = ProcessControl::new(ResumePolicy::Any, move || {
        LogSink::open(&directory, 1, 7, 10).ok()
    })
    .with_journal(Journal::in_dir(journal_dir.path()));

    assert!(control.recover_after_restart().is_empty());

    assert!(!path.exists());
    let kept: Vec<_> = std::fs::read_dir(journal_dir.path())
        .unwrap()
        .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert!(
        kept[0].starts_with("suspended.json.unreadable-"),
        "{kept:?}"
    );
    let text = log_text(log_dir.path());
    assert!(
        text.contains("process journal: suspended.json was not used"),
        "{text}"
    );
    // It works afterwards.
    let mut ledger = Ledger::default();
    ledger.note(TARGET, ProcessAction::Suspend, "p");
    control.persist(&ledger);
    assert_eq!(journal_pids(journal_dir.path()), [TARGET.pid]);
}

#[test]
fn an_entry_for_a_process_that_is_gone_is_dropped_and_logged() {
    let journal_dir = tempfile::tempdir().unwrap();
    let log_dir = tempfile::tempdir().unwrap();
    // Beyond any pid an operating system hands out, so no real process is touched.
    let gone = journal::JournalEntry::new(3_999_999_999, 5, "gone", 1_764_410_000);
    Journal::in_dir(journal_dir.path()).write(&[gone]).unwrap();
    let directory = log_dir.path().to_path_buf();
    let control = ProcessControl::new(ResumePolicy::Any, move || {
        LogSink::open(&directory, 1, 7, 10).ok()
    })
    .with_journal(Journal::in_dir(journal_dir.path()));

    control.recover_after_restart();

    if homedeck_system::is_elevated() {
        // Every action is refused, so the entry waits for an ordinary start.
        assert_eq!(journal_pids(journal_dir.path()), [3_999_999_999]);
        let text = log_text(log_dir.path());
        assert!(text.contains("outcome failed (elevated:"), "{text}");
        return;
    }
    assert!(journal_pids(journal_dir.path()).is_empty());
    assert!(control.lock().suspended().is_empty());
    let text = log_text(log_dir.path());
    assert!(
        text.contains(
            "process resume_on_start: pid 3999999999, name \"gone\", outcome failed (not_found"
        ),
        "{text}"
    );
}
