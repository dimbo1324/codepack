use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use std::path::PathBuf;

use super::*;

const PATIENCE: Duration = Duration::from_secs(120);
const SETTLE: Duration = Duration::from_millis(300);

type Finished = Receiver<(InventoryFinishedEvent, bool)>;
type Progress = Arc<Mutex<Vec<InventoryProgressEvent>>>;

fn options_for(destination: PathBuf, sections: &[&str]) -> InventoryOptions {
    InventoryOptions {
        destination: Some(destination),
        sections: sections.iter().map(ToString::to_string).collect(),
        ..InventoryOptions::default()
    }
}

fn spawn(runs: &Arc<RunRegistry>, options: InventoryOptions) -> (String, Finished, Progress) {
    let progress = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&progress);
    let (sender, receiver) = channel();
    let (id_sender, id_receiver) = channel::<String>();
    let registry = Arc::clone(runs);
    let run_id = spawn_inventory(
        Arc::clone(runs),
        options,
        move |event| seen.lock().unwrap().push(event),
        move |event| {
            let id = id_receiver.recv_timeout(PATIENCE).unwrap();
            sender.send((event, registry.is_running(&id))).unwrap();
        },
    );
    id_sender.send(run_id.clone()).unwrap();
    (run_id, receiver, progress)
}

fn exactly_one(receiver: &Finished) -> InventoryFinishedEvent {
    let (finished, still_registered) = receiver.recv_timeout(PATIENCE).unwrap();
    assert!(!still_registered, "finished before leaving the registry");
    match receiver.recv_timeout(SETTLE) {
        Err(RecvTimeoutError::Disconnected | RecvTimeoutError::Timeout) => {}
        Ok(second) => panic!("a second finished event: {second:?}"),
    }
    finished
}

#[test]
fn a_run_reports_progress_and_one_finished_event_with_a_clean_folder_path() {
    let (_guard, destination) = temp_destination();
    let runs = Arc::new(RunRegistry::default());

    let (run_id, finished, progress) = spawn(
        &runs,
        options_for(destination, &["path_entries", "hosts_file"]),
    );
    let event = exactly_one(&finished);

    assert_eq!(event.run_id, run_id);
    assert!(event.ok, "{:?}", event.error);
    let result = event.result.expect("a report");
    assert!(!result.folder.starts_with(r"\\?\"), "{}", result.folder);
    assert!(
        std::path::Path::new(&result.folder)
            .join("report.json")
            .is_file()
    );
    let events = progress.lock().unwrap();
    assert_eq!(events.len(), 4);
    assert!(events.iter().all(|e| e.run_id == run_id));
}

#[test]
fn a_destination_that_cannot_be_used_ends_in_an_error_event_not_a_hang() {
    let runs = Arc::new(RunRegistry::default());
    let (_guard, destination) = temp_destination();
    let file = destination.join("a-file");
    std::fs::write(&file, "x").unwrap();

    let (_, finished, _) = spawn(&runs, options_for(file.join("below"), &["path_entries"]));
    let event = exactly_one(&finished);

    assert!(!event.ok);
    assert!(event.error.is_some());
    assert!(event.result.is_none());
}

#[test]
fn an_unknown_section_ends_in_an_error_event() {
    let (_guard, destination) = temp_destination();
    let runs = Arc::new(RunRegistry::default());

    let (_, finished, _) = spawn(&runs, options_for(destination, &["no_such_section"]));
    let event = exactly_one(&finished);

    assert!(!event.ok);
    assert!(event.error.unwrap().contains("no_such_section"));
}

#[test]
fn cancelling_before_the_work_starts_gives_a_cancelled_event() {
    let (_guard, destination) = temp_destination();
    let runs = Arc::new(RunRegistry::default());
    let (_, cancel) = runs.start();
    cancel.cancel();

    let event = finish_of("run-x", &cancel, || {
        homedeck_inventory::run(
            &options_for(destination, &["path_entries"]),
            &cancel,
            &|_| {},
        )
    });

    assert!(event.ok);
    assert!(event.cancelled);
}

#[test]
fn a_panic_in_the_run_still_produces_the_one_finished_event() {
    let cancel = CancellationToken::new();
    let event = finish_of("run-1", &cancel, || panic!("a bug"));
    assert!(!event.ok);
    assert_eq!(event.error.as_deref(), Some(STOPPED_UNEXPECTEDLY));
    assert_eq!(event.error_code, Some("stopped_unexpectedly"));
}

#[test]
fn a_relative_destination_is_refused_by_the_call() {
    let relative = validate_destination(Some(std::path::Path::new("relative/out"))).unwrap_err();
    assert_eq!(relative.code, Some("not_absolute"));
    let unavailable = validate_destination(None).unwrap_err();
    assert_eq!(unavailable.code, Some("no_default_folder"));
    let (_guard, destination) = temp_destination();
    assert!(validate_destination(Some(&destination)).is_ok());
}

#[test]
fn the_plan_command_lists_sections_and_the_secrets_question() {
    let plan = tauri::async_runtime::block_on(inventory_plan()).unwrap();
    assert!(!plan.sections.is_empty());
    assert!(plan.questions.iter().any(|q| q.id == "include_secrets"));
}

#[test]
fn only_a_successful_uncancelled_run_has_a_folder_to_show() {
    let (_guard, destination) = temp_destination();
    let cancel = CancellationToken::new();
    let finished = finish_of("run-1", &cancel, || {
        homedeck_inventory::run(
            &options_for(destination, &["path_entries"]),
            &CancellationToken::new(),
            &|_| {},
        )
    });
    let folder = folder_to_reveal(&finished).expect("a folder");
    assert!(folder.join("report.json").is_file());

    let mut cancelled = finished.clone();
    cancelled.cancelled = true;
    assert_eq!(folder_to_reveal(&cancelled), None);

    let failed = finish_of("run-2", &cancel, || panic!("a bug"));
    assert_eq!(folder_to_reveal(&failed), None);
}
