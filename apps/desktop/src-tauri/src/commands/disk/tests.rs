use std::fs;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use super::*;

const PATIENCE: Duration = Duration::from_secs(30);
/// Long enough for a second `disk:finished` to show up if one were coming.
const SETTLE: Duration = Duration::from_millis(300);

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("node_modules/left-pad")).unwrap();
    fs::write(dir.path().join("package.json"), "{}").unwrap();
    fs::write(
        dir.path().join("node_modules/left-pad/index.js"),
        vec![b'x'; 100],
    )
    .unwrap();
    fs::write(dir.path().join("notes.txt"), vec![b'y'; 10]).unwrap();
    dir
}

/// Each finished payload, with whether its run was still registered when it arrived.
type Finished = Receiver<(DiskFinishedEvent, bool)>;
type Progress = Arc<Mutex<Vec<DiskProgressEvent>>>;

/// Drives the real thread and collects everything the webview would receive.
fn spawn(runs: &Arc<RunRegistry>, root: PathBuf) -> (String, Finished, Progress) {
    let progress = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&progress);
    let (sender, receiver) = channel();
    let (id_sender, id_receiver) = channel::<String>();
    let registry = Arc::clone(runs);
    let run_id = spawn_disk_scan(
        Arc::clone(runs),
        root,
        move |event| seen.lock().unwrap().push(event),
        move |event| {
            // Observed from inside the callback: the run must already be deregistered.
            let id = id_receiver.recv_timeout(PATIENCE).unwrap();
            let still_registered = registry.is_running(&id);
            sender.send((event, still_registered)).unwrap();
        },
    );
    id_sender.send(run_id.clone()).unwrap();
    (run_id, receiver, progress)
}

fn exactly_one(receiver: &Finished) -> DiskFinishedEvent {
    let (finished, still_registered) = receiver.recv_timeout(PATIENCE).unwrap();
    assert!(!still_registered, "finished before leaving the registry");
    match receiver.recv_timeout(SETTLE) {
        Err(RecvTimeoutError::Disconnected | RecvTimeoutError::Timeout) => {}
        Ok(second) => panic!("a second finished event: {second:?}"),
    }
    finished
}

#[test]
fn a_scan_reports_progress_and_one_report() {
    let dir = fixture();
    let runs = Arc::new(RunRegistry::default());
    let (run_id, receiver, progress) = spawn(&runs, dir.path().to_path_buf());

    let finished = exactly_one(&receiver);
    assert!(finished.ok, "{finished:?}");
    assert!(!finished.cancelled);
    assert_eq!(finished.error, None);
    assert_eq!(finished.run_id, run_id);
    let report = finished.report.as_ref().unwrap();
    assert_eq!(report.total_files, 3);
    assert_eq!(report.total_bytes, 112);
    assert_eq!(report.reclaimable[0].category, "node_modules");

    let progress = progress.lock().unwrap();
    let last = progress.last().expect("the final count is always sent");
    assert_eq!(last.files_seen, 3);
    assert!(progress.iter().all(|event| event.run_id == run_id));

    let json = serde_json::to_value(&finished).unwrap();
    for field in ["run_id", "ok", "cancelled", "error", "report"] {
        assert!(json.get(field).is_some(), "{field} is missing");
    }
    assert!(
        json.get("error_code").is_none(),
        "a clean run carries no error_code"
    );
    assert!(json["report"]["children"].is_array());
    assert_eq!(
        serde_json::to_value(last).unwrap(),
        serde_json::json!({ "run_id": run_id, "files_seen": 3 })
    );
}

#[test]
fn a_cancelled_scan_finishes_once_with_no_report() {
    let dir = fixture();
    let cancel = CancellationToken::new();
    cancel.cancel();
    let finished = finish_of("run-1", &cancel, || {
        homedeck_disk::scan(dir.path(), &DiskScanOptions::default(), &|_| {}, &cancel)
    });
    assert!(finished.cancelled, "{finished:?}");
    assert!(!finished.ok);
    assert!(finished.error.is_none());
    assert!(finished.report.is_none());
}

#[test]
fn cancelling_through_the_registry_never_ends_in_a_failure_or_a_stray_report() {
    let dir = fixture();
    let runs = Arc::new(RunRegistry::default());
    let (run_id, receiver, _) = spawn(&runs, dir.path().to_path_buf());
    runs.cancel(&run_id);

    // A tree this small may already be fully walked when the cancel lands, so either
    // outcome is legitimate; a failure, or a report beside `cancelled`, is not.
    let finished = exactly_one(&receiver);
    assert!(finished.error.is_none(), "{finished:?}");
    assert_ne!(finished.ok, finished.cancelled);
    assert_eq!(finished.report.is_some(), finished.ok);
}

#[test]
fn a_folder_that_vanished_ends_in_one_error() {
    let dir = tempfile::tempdir().unwrap();
    let runs = Arc::new(RunRegistry::default());
    let (_, receiver, _) = spawn(&runs, dir.path().join("gone"));

    let finished = exactly_one(&receiver);
    assert!(!finished.ok);
    assert!(!finished.cancelled);
    assert!(finished.error.as_deref().unwrap().contains("gone"));
    assert_eq!(finished.error_code, Some("not_found"));
    assert!(finished.report.is_none());
}

#[test]
fn a_panic_in_the_walk_still_produces_the_finished_payload() {
    let finished = finish_of("run-9", &CancellationToken::new(), || {
        panic!("simulated panic inside the walk")
    });
    assert_eq!(finished.run_id, "run-9");
    assert_eq!(finished.error.as_deref(), Some(STOPPED_UNEXPECTEDLY));
    assert_eq!(finished.error_code, Some("stopped_unexpectedly"));
    assert!(!finished.ok);
}

#[test]
fn only_an_absolute_existing_folder_is_accepted_and_it_is_kept_as_spelled() {
    let dir = fixture();
    let accepted = validate_scan_root(&dir.path().display().to_string()).unwrap();
    assert_eq!(accepted, dir.path());

    for (root, expected) in [
        (String::new(), "no folder"),
        ("   ".to_string(), "no folder"),
        ("relative/folder".to_string(), "absolute"),
        (
            dir.path().join("nope").display().to_string(),
            "not a folder",
        ),
        (
            dir.path().join("notes.txt").display().to_string(),
            "not a folder",
        ),
    ] {
        let error = validate_scan_root(&root).unwrap_err();
        assert!(
            error.message.contains(expected),
            "{root:?}: {}",
            error.message
        );
    }
}

#[test]
fn the_volumes_are_listed_with_the_contract_fields() {
    let volumes = tauri::async_runtime::block_on(list_volumes()).unwrap();
    assert!(!volumes.is_empty());
    let json = serde_json::to_value(&volumes[0]).unwrap();
    for field in [
        "mount_point",
        "total_bytes",
        "available_bytes",
        "file_system",
    ] {
        assert!(json.get(field).is_some(), "{field} is missing");
    }
}
