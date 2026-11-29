use std::fs;
use std::path::Path;

use homedeck_core::CancellationToken;
use homedeck_core::config::Config;

use super::*;
use crate::error::{EngineError, Result};

mod planning;
mod scope;
mod split;

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(root.join("README.md"), "# Demo\n").unwrap();
    fs::write(root.join("config.yaml"), "password: hunter2-secret-value\n").unwrap();
    fs::write(root.join(".env"), "API_KEY=abc\n").unwrap();
    fs::write(root.join("logo.png"), [0x89, b'P', b'N', b'G', 0, 0, 0, 1]).unwrap();
    dir
}

fn export(
    root: &Path,
    out: &Path,
    options: &SingleFileOptions,
    on_progress: &dyn Fn(usize, usize),
    cancel: &CancellationToken,
) -> Result<SingleFileOutcome> {
    let config = Config::default();
    let job = SingleFileJob {
        source_root: root,
        config: &config,
        options,
        previous_snapshot: None,
    };
    export_single_file(&job, out, on_progress, cancel)
}

fn run(root: &Path, out: &Path, options: &SingleFileOptions) -> SingleFileOutcome {
    export(root, out, options, &|_, _| {}, &CancellationToken::new()).unwrap()
}

#[test]
fn markdown_with_relative_paths_is_the_default() {
    let source = project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.md");
    let outcome = run(source.path(), &out, &SingleFileOptions::default());

    let text = fs::read_to_string(&out).unwrap();
    assert!(
        text.contains("## `src/main.rs`\n\n```rust\nfn main() {}\n```"),
        "{text}"
    );
    assert!(!text.contains(&source.path().display().to_string()));
    assert_eq!(outcome.output_bytes, text.len() as u64);
    assert!(outcome.files_written >= 3);
}

#[test]
fn files_are_written_in_case_insensitive_path_order() {
    let source = project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.md");
    run(source.path(), &out, &SingleFileOptions::default());
    let text = fs::read_to_string(&out).unwrap();
    let readme = text.find("README.md").unwrap();
    let main = text.find("src/main.rs").unwrap();
    assert!(readme < main);
}

#[test]
fn absolute_paths_name_the_real_location() {
    let source = project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.txt");
    let options = SingleFileOptions {
        format: SingleFileFormat::Text,
        path_style: PathStyle::Absolute,
        safety_mode: "full".to_string(),
        ..SingleFileOptions::default()
    };
    run(source.path(), &out, &options);
    let text = fs::read_to_string(&out).unwrap();
    let expected = source.path().join("src").join("main.rs");
    assert!(
        text.contains(&format!("FILE: {}", expected.display())),
        "{text}"
    );
    assert!(!text.contains("```"));
}

#[test]
fn safe_mode_excludes_env_files_and_redacts_secrets() {
    let source = project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.md");
    let outcome = run(source.path(), &out, &SingleFileOptions::default());
    let text = fs::read_to_string(&out).unwrap();
    assert!(!text.contains("API_KEY=abc"), "{text}");
    assert!(!text.contains("hunter2-secret-value"), "{text}");
    assert!(outcome.redacted_substitutions >= 1);
    assert!(outcome.excluded_by_plan >= 1);
}

#[test]
fn full_mode_keeps_everything_readable_unredacted() {
    let source = project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.md");
    let options = SingleFileOptions {
        safety_mode: "full".to_string(),
        ..SingleFileOptions::default()
    };
    let outcome = run(source.path(), &out, &options);
    let text = fs::read_to_string(&out).unwrap();
    assert!(text.contains("API_KEY=abc"));
    assert!(text.contains("hunter2-secret-value"));
    assert_eq!(outcome.redacted_substitutions, 0);
}

#[test]
fn binary_content_is_skipped_and_counted() {
    let source = project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.md");
    let options = SingleFileOptions {
        safety_mode: "full".to_string(),
        ..SingleFileOptions::default()
    };
    let outcome = run(source.path(), &out, &options);
    let text = fs::read_to_string(&out).unwrap();
    assert!(!text.contains("logo.png"));
    assert_eq!(outcome.skipped_binary, 1);
}

#[test]
fn writing_inside_the_source_is_refused() {
    let source = project();
    let out = source.path().join("dump.md");
    let error = export(
        source.path(),
        &out,
        &SingleFileOptions::default(),
        &|_, _| {},
        &CancellationToken::new(),
    )
    .unwrap_err();
    assert!(
        matches!(error, EngineError::OutputInsideSource { .. }),
        "{error:?}"
    );
    assert!(!out.exists());
}

#[test]
fn cancellation_leaves_no_partial_and_keeps_an_earlier_file() {
    let source = project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.md");
    fs::write(&out, "earlier").unwrap();
    let cancel = CancellationToken::new();
    let cancel_on_progress = cancel.clone();
    let error = export(
        source.path(),
        &out,
        &SingleFileOptions::default(),
        &move |_, _| cancel_on_progress.cancel(),
        &cancel,
    )
    .unwrap_err();
    assert!(matches!(error, EngineError::Cancelled), "{error:?}");
    assert_eq!(fs::read_to_string(&out).unwrap(), "earlier");
    assert_eq!(names(dest.path()), ["dump.md"]);
}

#[test]
fn progress_reaches_the_total() {
    let source = project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.md");
    let last = std::sync::Mutex::new((0, 0));
    export(
        source.path(),
        &out,
        &SingleFileOptions::default(),
        &|done, total| *last.lock().unwrap() = (done, total),
        &CancellationToken::new(),
    )
    .unwrap();
    let (done, total) = *last.lock().unwrap();
    assert_eq!(done, total);
    assert!(total > 0);
}

#[test]
fn values_parse_with_defaults() {
    assert_eq!(SingleFileFormat::from_value("TXT"), SingleFileFormat::Text);
    assert_eq!(
        SingleFileFormat::from_value("anything"),
        SingleFileFormat::Markdown
    );
    assert_eq!(PathStyle::from_value("Absolute"), PathStyle::Absolute);
    assert_eq!(PathStyle::from_value(""), PathStyle::Relative);
}

#[test]
fn the_default_name_follows_the_project() {
    assert_eq!(
        default_file_name(Path::new("/work/my-app"), SingleFileFormat::Markdown),
        "my-app-source.md"
    );
    assert_eq!(
        default_file_name(Path::new("/work/my-app"), SingleFileFormat::Text),
        "my-app-source.txt"
    );
}
