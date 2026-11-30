use std::cell::RefCell;
use std::fs;

use homedeck_engine::single_file::PathStyle;

use super::*;

mod plan_and_copy;

/// The history a run that needs no baseline must never open.
fn no_history() -> CommandResult<Connection> {
    panic!("only the last_export scope reads the history")
}

fn fixture_project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(root.join("README.md"), "# Demo\n").unwrap();
    fs::write(root.join("config.yaml"), "password: hunter2-secret-value\n").unwrap();
    fs::write(root.join(".env"), "API_KEY=fixture-value-not-a-real-key\n").unwrap();
    fs::write(root.join("logo.png"), [0x89, b'P', b'N', b'G', 0, 0, 0, 1]).unwrap();
    dir
}

fn canonical(dir: &tempfile::TempDir) -> PathBuf {
    dir.path().canonicalize().unwrap()
}

fn options(format: &str, path_style: &str, safety_mode: &str) -> SingleFileOptions {
    SingleFileOptions {
        format: SingleFileFormat::from_value(format),
        path_style: PathStyle::from_value(path_style),
        safety_mode: safety_mode.to_string(),
        ..SingleFileOptions::default()
    }
}

fn run(
    root: &Path,
    output: &Path,
    options: &SingleFileOptions,
) -> (SingleFileFinishedEvent, Vec<SingleFileProgressEvent>) {
    let events = RefCell::new(Vec::new());
    let finished = run_single_file(
        "run-test",
        root,
        output,
        &Config::default(),
        options,
        no_history,
        &|event| events.borrow_mut().push(event),
        &CancellationToken::new(),
    );
    (finished, events.into_inner())
}

#[test]
fn markdown_with_relative_paths_writes_the_project_into_one_file() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.md");

    let (finished, _) = run(&root, &output, &options("md", "relative", "full"));

    assert!(finished.ok, "{finished:?}");
    let text = fs::read_to_string(&output).unwrap();
    assert!(
        text.contains("## `src/main.rs`\n\n```rust\nfn main() {}\n```"),
        "{text}"
    );
    assert!(!text.contains(&root.display().to_string()), "{text}");
    assert_eq!(finished.output_path, Some(output.display().to_string()));
}

#[test]
fn text_with_absolute_paths_names_each_file_where_it_lives() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.txt");

    let (finished, _) = run(&root, &output, &options("txt", "absolute", "full"));

    assert!(finished.ok, "{finished:?}");
    let text = fs::read_to_string(&output).unwrap();
    let main = root.join("src").join("main.rs");
    assert!(
        text.contains(&format!("FILE: {}", main.display())),
        "{text}"
    );
    assert!(!text.contains("```"), "{text}");
}

#[test]
fn the_finished_payload_carries_the_engines_counts() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.md");

    let (finished, _) = run(&root, &output, &options("md", "relative", "full"));

    assert!(finished.ok);
    assert!(!finished.cancelled);
    assert_eq!(finished.error, None);
    assert_eq!(finished.files_written, 4, "{finished:?}");
    assert_eq!(finished.skipped_binary, 1);
    assert_eq!(finished.skipped_too_large, 0);
    assert_eq!(finished.skipped_unreadable, 0);
    assert_eq!(finished.excluded_by_plan, 0);
    assert_eq!(finished.redacted_substitutions, 0);
    assert_eq!(finished.output_bytes, fs::metadata(&output).unwrap().len());
}

#[test]
fn safe_mode_excludes_credential_files_and_counts_redactions() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.md");

    let (finished, _) = run(&root, &output, &options("md", "relative", "safe"));

    assert!(finished.ok, "{finished:?}");
    let text = fs::read_to_string(&output).unwrap();
    assert!(!text.contains("fixture-value-not-a-real-key"), "{text}");
    assert!(!text.contains("hunter2-secret-value"), "{text}");
    assert!(finished.excluded_by_plan >= 1, "{finished:?}");
    assert!(finished.redacted_substitutions >= 1, "{finished:?}");
}

#[test]
fn the_last_progress_event_reports_every_file_done() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.md");

    let (_, events) = run(&root, &output, &options("md", "relative", "full"));

    let last = events.last().expect("at least the final event is sent");
    assert_eq!(last.run_id, "run-test");
    assert_eq!(last.done, last.total);
    assert!(last.total > 0);
}

#[test]
fn cancelling_mid_run_reports_cancelled_and_leaves_no_file() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.md");
    let cancel = CancellationToken::new();

    let finished = run_single_file(
        "run-cancel",
        &root,
        &output,
        &Config::default(),
        &options("md", "relative", "full"),
        no_history,
        &|_| cancel.cancel(),
        &cancel,
    );

    assert!(finished.cancelled, "{finished:?}");
    assert!(!finished.ok);
    assert_eq!(finished.error, None);
    assert_eq!(finished.output_path, None);
    assert_eq!(finished.files_written, 0);
    assert!(!output.exists());
    assert_eq!(fs::read_dir(dest.path()).unwrap().count(), 0);
}

#[test]
fn a_run_cancelled_before_it_starts_writes_nothing() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.md");
    let cancel = CancellationToken::new();
    cancel.cancel();

    let finished = run_single_file(
        "run-cancel",
        &root,
        &output,
        &Config::default(),
        &SingleFileOptions::default(),
        no_history,
        &|_| {},
        &cancel,
    );

    assert!(finished.cancelled, "{finished:?}");
    assert!(!output.exists());
}

#[test]
fn a_destination_inside_the_project_is_refused_before_the_run_starts() {
    let source = fixture_project();
    let root = canonical(&source);
    let inside = root.join("out").join("dump.md");

    let error = validate_output_path(&root, &inside.display().to_string()).unwrap_err();

    assert!(error.message.contains("inside"), "{}", error.message);
    assert!(!root.join("out").exists());
}

#[test]
fn the_engine_refuses_a_destination_inside_the_project_too() {
    let source = fixture_project();
    let root = canonical(&source);
    let inside = root.join("dump.md");

    let (finished, _) = run(&root, &inside, &SingleFileOptions::default());

    assert!(!finished.ok);
    assert!(!finished.cancelled);
    assert!(finished.error.is_some(), "{finished:?}");
    assert_eq!(finished.error_code, Some("inside_source"));
    assert!(!inside.exists());
}

#[test]
fn an_output_in_a_folder_that_does_not_exist_yet_is_accepted() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("new").join("dump.md");

    let validated = validate_output_path(&root, &output.display().to_string()).unwrap();
    assert_eq!(validated, output);
    assert!(!dest.path().join("new").exists());
}

#[test]
fn unusable_output_paths_are_refused() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let blocker = dest.path().join("a-file");
    fs::write(&blocker, "x").unwrap();

    for (path, expected) in [
        (String::new(), "no output file"),
        ("   ".to_string(), "no output file"),
        ("relative/dump.md".to_string(), "absolute"),
        (dest.path().display().to_string(), "is a folder"),
        (
            blocker.join("dump.md").display().to_string(),
            "is not a folder",
        ),
    ] {
        let error = validate_output_path(&root, &path).unwrap_err();
        assert!(
            error.message.contains(expected),
            "{path:?}: {}",
            error.message
        );
    }
}

#[test]
fn the_default_name_follows_the_project_and_the_format() {
    let source = tempfile::tempdir().unwrap();
    let project = source.path().join("my-app");
    fs::create_dir_all(&project).unwrap();
    let root = project.display().to_string();

    assert_eq!(
        default_single_file_name(root.clone(), "md".to_string()),
        "my-app-source.md"
    );
    assert_eq!(
        default_single_file_name(root, "txt".to_string()),
        "my-app-source.txt"
    );
    assert_eq!(
        default_single_file_name("/nowhere/other-app".to_string(), "md".to_string()),
        "other-app-source.md"
    );
}

#[test]
fn the_throttle_sends_the_first_and_final_events_and_thins_the_rest() {
    let throttle = ProgressThrottle::default();
    let start = Instant::now();
    let total = PROGRESS_FILE_STRIDE * 4;

    assert!(throttle.should_emit(1, total, start));
    assert!(!throttle.should_emit(2, total, start));
    assert!(throttle.should_emit(1 + PROGRESS_FILE_STRIDE, total, start));
    assert!(!throttle.should_emit(2 + PROGRESS_FILE_STRIDE, total, start));
    assert!(throttle.should_emit(
        3 + PROGRESS_FILE_STRIDE,
        total,
        start + PROGRESS_MIN_INTERVAL
    ));
    assert!(throttle.should_emit(total, total, start + PROGRESS_MIN_INTERVAL));
}

#[test]
fn event_payloads_have_the_shape_the_frontend_reads() {
    let progress = serde_json::to_value(SingleFileProgressEvent {
        run_id: "run-1".to_string(),
        done: 3,
        total: 9,
    })
    .unwrap();
    assert_eq!(progress["run_id"], "run-1");
    assert_eq!(progress["done"], 3);
    assert_eq!(progress["total"], 9);

    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let (finished, _) = run(
        &root,
        &dest.path().join("dump.md"),
        &SingleFileOptions::default(),
    );
    let json = serde_json::to_value(finished).unwrap();
    let mut keys: Vec<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "cancelled",
            "error",
            "estimated_tokens",
            "excluded_by_plan",
            "files_written",
            "ok",
            "output_bytes",
            "output_path",
            "output_paths",
            "redacted_substitutions",
            "run_id",
            "skipped_binary",
            "skipped_too_large",
            "skipped_unreadable",
        ]
    );
}
