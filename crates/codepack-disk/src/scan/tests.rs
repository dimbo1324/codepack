//! Behaviour that needs the internals: the progress interval, mid-walk cancellation and
//! a directory that cannot be opened.

use std::sync::Mutex;

use super::*;

fn tree_with_files(count: usize) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for index in 0..count {
        fs::write(dir.path().join(format!("file-{index}")), b"x").unwrap();
    }
    dir
}

fn recorded_progress(dir: &Path, interval: Duration) -> Vec<u64> {
    let seen = Mutex::new(Vec::new());
    scan_with_interval(
        dir,
        &DiskScanOptions::default(),
        &|files| seen.lock().unwrap().push(files),
        &CancellationToken::new(),
        interval,
    )
    .unwrap();
    seen.into_inner().unwrap()
}

#[test]
fn cancellation_is_honoured_between_two_files_of_one_directory() {
    let dir = tree_with_files(50);
    let cancel = CancellationToken::new();
    let seen = Mutex::new(Vec::new());

    let result = scan_with_interval(
        dir.path(),
        &DiskScanOptions::default(),
        &|files| {
            seen.lock().unwrap().push(files);
            cancel.cancel();
        },
        &cancel,
        Duration::ZERO,
    );

    assert!(matches!(result, Err(DiskError::Cancelled)), "{result:?}");
    // The token was set while the first file was being counted; a check made only
    // between directories would have counted all fifty.
    assert_eq!(seen.into_inner().unwrap(), [1]);
}

#[test]
fn an_unthrottled_scan_reports_every_file_in_order() {
    let dir = tree_with_files(20);

    let seen = recorded_progress(dir.path(), Duration::ZERO);

    assert!(seen.windows(2).all(|pair| pair[0] <= pair[1]), "{seen:?}");
    assert_eq!(seen.len(), 21, "one per file plus the final count");
    assert_eq!(seen.last(), Some(&20));
}

#[test]
fn a_long_interval_leaves_only_the_final_report() {
    let dir = tree_with_files(200);

    let seen = recorded_progress(dir.path(), Duration::from_secs(3600));

    assert_eq!(seen, [200]);
}

#[test]
fn a_directory_that_cannot_be_opened_is_counted_and_does_not_stall_its_parent() {
    let cancel = CancellationToken::new();
    let progress = Progress::new(&|_| {}, PROGRESS_INTERVAL);
    let walk = Walk::new(&DiskScanOptions::default(), progress, &cancel);
    let dir = tempfile::tempdir().unwrap();
    let parent = Arc::new(Node::new(dir.path().to_path_buf(), None, true, None));
    parent.pending.fetch_add(1, Ordering::SeqCst);
    let vanished = Arc::new(Node::new(
        dir.path().join("vanished"),
        Some(Arc::clone(&parent)),
        true,
        None,
    ));

    rayon::scope(|scope| walk.visit(scope, vanished, None));

    assert_eq!(walk.unreadable.load(Ordering::SeqCst), 1);
    assert_eq!(parent.pending.load(Ordering::SeqCst), 1);
    assert_eq!(into_entries(walk.children).len(), 1);
}

#[test]
fn totals_saturate_instead_of_wrapping() {
    let node = Node::new(PathBuf::from("n"), None, true, None);

    node.add(u64::MAX - 1, 1);
    node.add(10, 1);

    assert_eq!(node.bytes.load(Ordering::SeqCst), u64::MAX);
    assert_eq!(node.files.load(Ordering::SeqCst), 2);
}
