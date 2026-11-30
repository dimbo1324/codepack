use super::*;

// --- The debounce (audit No. 17) --------------------------------------------------
//
// The old code was a leading-edge throttle: it emitted the first event of a burst and
// left the rest in a buffer nothing drained. There was no test, which is why the
// defect survived — so these describe the behaviour rather than the implementation.

/// Upper bound on waiting for a notification. Generous on purpose: it is only ever
/// reached when something is genuinely broken, never as a stand-in for "long enough".
const PATIENCE: Duration = Duration::from_secs(60);

/// Quiet period for the tests that push several times and need them to be one burst. Far
/// wider than `DEBOUNCE`: a test thread descheduled for longer than the quiet period
/// between two pushes splits the burst, which is how this test failed under load.
const WIDE_QUIET: Duration = Duration::from_secs(3);

type Notification = (Vec<String>, bool);

fn collecting(
    quiet: Duration,
) -> (
    Coalescer,
    std::thread::JoinHandle<()>,
    std::sync::mpsc::Receiver<Notification>,
) {
    let (sender, receiver) = std::sync::mpsc::channel();
    let (coalescer, aggregator) = Coalescer::start_with_quiet(quiet, move |paths, truncated| {
        let _ = sender.send((paths, truncated));
    });
    (coalescer, aggregator, receiver)
}

/// One burst of N changes must produce exactly one notification carrying all N.
#[test]
fn a_burst_produces_one_notification_carrying_every_path() {
    let (coalescer, aggregator, received) = collecting(WIDE_QUIET);

    // What an editor save looks like: several events in immediate succession, with no
    // sleep between them. The quiet period is wide enough that the pushes cannot be
    // separated by it; the gap between bursts is what
    // `two_separated_bursts_are_two_notifications` covers.
    for index in 0..4 {
        coalescer.push([format!("/project/src/file{index}.rs")]);
    }

    let first = received
        .recv_timeout(PATIENCE)
        .expect("the burst was never notified");
    coalescer.stop();
    let _ = aggregator.join();
    let extra: Vec<_> = received.try_iter().collect();

    assert_eq!(first.0.len(), 4, "every path in the burst: {first:?}");
    assert!(!first.1, "nothing was dropped");
    assert!(extra.is_empty(), "one burst is one notification: {extra:?}");
}

/// The defect itself: the *last* change of a burst must arrive even when nothing
/// follows it. The old throttle left it in a buffer until the next change, which
/// might never come.
#[test]
fn the_final_change_of_a_burst_is_not_left_behind() {
    let (coalescer, aggregator, received) = collecting(WIDE_QUIET);

    coalescer.push(["/project/first.rs".to_string()]);
    coalescer.push(["/project/last.rs".to_string()]);

    let (paths, _) = received
        .recv_timeout(PATIENCE)
        .expect("the burst was never notified");
    coalescer.stop();
    let _ = aggregator.join();

    assert!(
        paths.iter().any(|path| path.ends_with("last.rs")),
        "the last change of a burst never reached the UI: {paths:?}"
    );
}

/// Two bursts separated by more than the quiet period are two notifications, not one
/// — otherwise the debounce would swallow a genuinely separate edit.
#[test]
fn two_separated_bursts_are_two_notifications() {
    let (coalescer, aggregator, received) = collecting(DEBOUNCE);

    coalescer.push(["/project/a.rs".to_string()]);
    // Waited for, not slept past: the second push then cannot land inside the first
    // one's quiet period however the machine is scheduled.
    let first = received
        .recv_timeout(PATIENCE)
        .expect("the first burst was never notified");
    coalescer.push(["/project/b.rs".to_string()]);
    let second = received
        .recv_timeout(PATIENCE)
        .expect("the second burst was never notified");

    coalescer.stop();
    let _ = aggregator.join();

    assert_eq!(first.0, ["/project/a.rs"]);
    assert_eq!(second.0, ["/project/b.rs"]);
}

/// A checkout of a large branch must not grow the buffer without limit; past the cap
/// the notification says so rather than showing a partial list as if it were whole.
#[test]
fn an_enormous_burst_is_capped_and_says_that_it_was() {
    let (coalescer, aggregator, received) = collecting(DEBOUNCE);

    coalescer.push((0..MAX_PENDING_PATHS + 500).map(|index| format!("/project/f{index}")));

    let (paths, truncated) = received
        .recv_timeout(PATIENCE)
        .expect("the burst was never notified");
    coalescer.stop();
    let _ = aggregator.join();

    assert_eq!(paths.len(), MAX_PENDING_PATHS);
    assert!(truncated, "the truncation must be reported, not hidden");
}

/// Stopping ends the aggregator thread. `ActiveWatch::drop` relies on this: a thread
/// still holding an `AppHandle` after the window closes is how shutdown hangs.
#[test]
fn stopping_ends_the_aggregator_thread() {
    let (coalescer, aggregator) = Coalescer::start(|_, _| {});
    coalescer.push(["/project/a.rs".to_string()]);
    coalescer.stop();

    // `join` returning at all is the assertion; a leaked thread would hang here.
    assert!(aggregator.join().is_ok());
}

// With subscriptions non-recursive and scoped to survivor directories (audit
// 2026-09-07, L-2), `notify` cannot structurally deliver an event for a path nested
// inside an ignored directory — nothing was ever watching there. What `is_reportable`
// still has to filter is narrower: an ignored directory's *own* creation event
// (reported at the level of its already-watched parent), and a path outside the
// watched tree entirely.

#[test]
fn an_ignored_directorys_own_creation_is_not_reported() {
    // A dependency install churns thousands of files inside it; reporting even its
    // own creation would be the first line of a flood.
    let root = Path::new("/project");
    let matcher = IgnoredDirMatcher::new(["target".to_string()]);

    assert!(!is_reportable(
        Path::new("/project/node_modules"),
        root,
        &matcher
    ));
    assert!(!is_reportable(Path::new("/project/target"), root, &matcher));
}

#[test]
fn a_change_to_a_real_source_file_is_reported() {
    let root = Path::new("/project");
    let matcher = IgnoredDirMatcher::new(std::iter::empty());
    assert!(is_reportable(
        Path::new("/project/src/main.rs"),
        root,
        &matcher
    ));
    assert!(is_reportable(
        Path::new("/project/README.md"),
        root,
        &matcher
    ));
}

#[test]
fn matching_is_case_insensitive_because_two_of_the_three_platforms_are() {
    let root = Path::new("/project");
    let matcher = IgnoredDirMatcher::new(std::iter::empty());
    assert!(!is_reportable(
        Path::new("/project/Node_Modules"),
        root,
        &matcher
    ));
}

#[test]
fn a_path_outside_the_watched_tree_is_not_reported() {
    let root = Path::new("/project");
    let matcher = IgnoredDirMatcher::new(std::iter::empty());
    assert!(!is_reportable(
        Path::new("/elsewhere/file.rs"),
        root,
        &matcher
    ));
}

#[test]
fn the_matcher_includes_the_scanners_own_defaults() {
    // The watch must agree with the export about what counts as project content.
    let dir = tempfile::tempdir().unwrap();
    let matcher = ignored_dir_matcher(dir.path(), &Config::default());
    assert!(matcher.is_ignored(Path::new("node_modules")));
    assert!(matcher.is_ignored(Path::new(".git")));
}

#[test]
fn a_user_configured_extra_directory_is_honoured() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        extra_ignored_dirs: vec!["Vendor".to_string()],
        ..Config::default()
    };
    let matcher = ignored_dir_matcher(dir.path(), &config);
    assert!(matcher.is_ignored(Path::new("vendor")));
}

#[test]
fn a_stack_detected_directory_is_honoured() {
    // A Rust project's `target` is not listed in the base defaults; the stack
    // detector is what adds it.
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("Cargo.toml"), "[package]\nname=\"x\"\n").unwrap();
    let matcher = ignored_dir_matcher(dir.path(), &Config::default());
    assert!(
        matcher.is_ignored(Path::new("target")),
        "stack-detected directories are not ignored"
    );
}
