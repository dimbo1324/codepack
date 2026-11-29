//! The request object, the dry run, the clipboard, splitting and the scopes.

use std::collections::HashMap;
use std::path::Path;

use homedeck_core::AppPaths;
use homedeck_core::progress_channel;

use super::*;
use crate::commands::open_database_at;

/// A temporary history database, opened the way the command opens the real one.
fn history(paths: &AppPaths) -> impl FnOnce() -> CommandResult<Connection> + '_ {
    || open_database_at(paths)
}

fn plan(root: &Path, options: &SingleFileOptions) -> SingleFilePlanReport {
    plan_with(
        root,
        &Config::default(),
        options,
        no_history,
        &CancellationToken::new(),
    )
    .unwrap()
}

fn copy(root: &Path, options: &SingleFileOptions) -> CommandResult<SingleFileClipboard> {
    copy_with(
        root,
        &Config::default(),
        options,
        no_history,
        CLIPBOARD_MAX_BYTES,
        &CancellationToken::new(),
    )
}

fn planned_paths(report: &SingleFilePlanReport) -> Vec<&str> {
    report
        .files
        .iter()
        .map(|file| file.relative_path.as_str())
        .collect()
}

#[test]
fn the_request_object_the_webview_sends_decodes_field_for_field() {
    let options: SingleFileOptions = serde_json::from_value(serde_json::json!({
        "format": "txt",
        "path_style": "absolute",
        "safety_mode": "balanced",
        "include_tree": true,
        "split_max_tokens": 1000,
        "scope": "last_export",
        "file_overrides": { "src/main.rs": false }
    }))
    .unwrap();
    assert_eq!(options.format, SingleFileFormat::Text);
    assert_eq!(options.path_style, PathStyle::Absolute);
    assert_eq!(options.safety_mode, "balanced");
    assert!(options.include_tree);
    assert_eq!(options.split_max_tokens, Some(1000));
    assert_eq!(options.scope, SingleFileScope::LastExport);
    assert_eq!(
        options.file_overrides,
        HashMap::from([("src/main.rs".to_string(), false)])
    );

    let unsplit: SingleFileOptions =
        serde_json::from_value(serde_json::json!({ "split_max_tokens": null })).unwrap();
    assert_eq!(unsplit.split_max_tokens, None);
}

#[test]
fn a_plan_has_the_contract_fields_and_writes_nothing() {
    let source = fixture_project();
    let root = canonical(&source);
    let before = fs::read_dir(&root).unwrap().count();

    let report = plan(&root, &options("md", "relative", "safe"));

    assert!(planned_paths(&report).contains(&"src/main.rs"));
    assert!(!planned_paths(&report).contains(&".env"));
    assert_eq!(report.parts, 1);
    assert!(report.total_bytes > 0);
    assert!(report.estimated_tokens > 0);
    assert_eq!(fs::read_dir(&root).unwrap().count(), before);

    let json = serde_json::to_value(&report).unwrap();
    let mut keys: Vec<&String> = json.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "estimated_tokens",
            "excluded_by_plan",
            "files",
            "parts",
            "skipped_binary",
            "skipped_too_large",
            "skipped_unreadable",
            "total_bytes",
            "warnings",
        ]
    );
    let mut file_keys: Vec<&String> = json["files"][0].as_object().unwrap().keys().collect();
    file_keys.sort();
    assert_eq!(file_keys, ["relative_path", "size_bytes", "tokens"]);
}

#[test]
fn a_per_file_choice_spelled_as_the_plan_spells_it_is_honoured() {
    let source = fixture_project();
    let root = canonical(&source);
    let without = SingleFileOptions {
        file_overrides: HashMap::from([("src/main.rs".to_string(), false)]),
        ..options("md", "relative", "safe")
    };
    let report = plan(&root, &without);
    assert!(!planned_paths(&report).contains(&"src/main.rs"));
    assert!(planned_paths(&report).contains(&"README.md"));
    assert!(report.excluded_by_plan >= 1);
}

#[test]
fn the_plan_the_file_and_the_clipboard_agree() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.md");
    let options = SingleFileOptions {
        include_tree: true,
        ..options("md", "relative", "safe")
    };

    let planned = plan(&root, &options);
    let copied = copy(&root, &options).unwrap();
    let (finished, _) = run(&root, &output, &options);

    let written = fs::read_to_string(&output).unwrap();
    assert_eq!(copied.text, written);
    assert_eq!(copied.bytes, written.len() as u64);
    assert_eq!(copied.bytes, planned.total_bytes);
    assert_eq!(finished.output_bytes, planned.total_bytes);
    assert_eq!(finished.estimated_tokens, planned.estimated_tokens);
    assert_eq!(copied.estimated_tokens, planned.estimated_tokens);
    assert_eq!(finished.excluded_by_plan, planned.excluded_by_plan);

    let json = serde_json::to_value(&copied).unwrap();
    assert_eq!(json.as_object().unwrap().len(), 3);
}

#[test]
fn a_full_mode_file_is_unredacted_but_the_clipboard_never_is() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.md");
    let full = options("md", "relative", "full");

    let (finished, _) = run(&root, &output, &full);
    assert!(finished.ok);
    let written = fs::read_to_string(&output).unwrap();
    assert!(
        written.contains("hunter2-secret-value"),
        "precondition: the full mode writes the file as it is"
    );

    let copied = copy(&root, &full).unwrap();
    assert!(!copied.text.contains("hunter2-secret-value"));
    assert!(!copied.text.contains("fixture-value-not-a-real-key"));
    assert!(copied.text.contains("<REDACTED>"));
    // The mode still selects the files: `.env` is there, redacted.
    assert!(copied.text.contains(".env"));
    assert_eq!(copied.bytes, copied.text.len() as u64);
    assert_eq!(
        copied.estimated_tokens,
        homedeck_tokens::estimate_tokens_fallback(copied.bytes)
    );
}

#[test]
fn a_document_too_large_for_the_clipboard_is_refused() {
    let source = fixture_project();
    let root = canonical(&source);
    let error = copy_with(
        &root,
        &Config::default(),
        &SingleFileOptions::default(),
        no_history,
        16,
        &CancellationToken::new(),
    )
    .unwrap_err();
    assert!(!error.message.is_empty());
}

#[test]
fn a_cancelled_plan_and_copy_fail_instead_of_answering_partially() {
    let source = fixture_project();
    let root = canonical(&source);
    let cancel = CancellationToken::new();
    cancel.cancel();
    let config = Config::default();
    let options = SingleFileOptions::default();
    assert!(plan_with(&root, &config, &options, no_history, &cancel).is_err());
    assert!(
        copy_with(
            &root,
            &config,
            &options,
            no_history,
            CLIPBOARD_MAX_BYTES,
            &cancel
        )
        .is_err()
    );
}

#[test]
fn a_split_run_lists_every_part_it_wrote() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.md");
    let split = SingleFileOptions {
        split_max_tokens: Some(1),
        ..options("md", "relative", "safe")
    };

    let planned = plan(&root, &split);
    let (finished, _) = run(&root, &output, &split);

    assert!(finished.ok, "{finished:?}");
    assert!(planned.parts > 1);
    assert_eq!(finished.output_paths.len(), planned.parts);
    assert_eq!(finished.output_path.as_ref(), finished.output_paths.first());
    assert!(finished.output_paths[0].ends_with("dump.part1.md"));
    let on_disk: u64 = finished
        .output_paths
        .iter()
        .map(|path| fs::metadata(path).unwrap().len())
        .sum();
    assert_eq!(on_disk, finished.output_bytes);
}

#[test]
fn the_last_export_scope_compares_against_the_desktops_own_export() {
    let data = tempfile::tempdir().unwrap();
    let paths = AppPaths::for_root(data.path());
    let source = fixture_project();
    // The spelling `start_export` records the project under.
    let root = resolve_project_root(&source.path().display().to_string()).unwrap();
    let out = tempfile::tempdir().unwrap();
    let config = Config {
        export_profile: "quick".to_string(),
        ..Config::default()
    };
    let (sender, receiver) = progress_channel();
    let exported = crate::commands::export::run_to_completion(
        &mut open_database_at(&paths).unwrap(),
        &root,
        out.path(),
        &config,
        &HashMap::new(),
        &sender,
        &CancellationToken::new(),
    )
    .unwrap();
    drop(receiver);
    assert!(exported.successful, "{exported:?}");

    fs::write(root.join("src/main.rs"), "fn main() { changed(); }\n").unwrap();
    fs::write(root.join("src/new.rs"), "fn new() {}\n").unwrap();
    let since = SingleFileOptions {
        scope: SingleFileScope::LastExport,
        ..options("md", "relative", "safe")
    };

    let report = plan_with(
        &root,
        &config,
        &since,
        history(&paths),
        &CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(planned_paths(&report), ["src/main.rs", "src/new.rs"]);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    // README.md and config.yaml are unchanged, so the scope left them out and they are
    // counted with what the plan excluded.
    assert!(report.excluded_by_plan >= 2, "{report:?}");

    let output = out.path().join("since.md");
    let finished = run_single_file(
        "run-since",
        &root,
        &output,
        &config,
        &since,
        history(&paths),
        &|_| {},
        &CancellationToken::new(),
    );
    assert!(finished.ok, "{finished:?}");
    assert_eq!(finished.files_written, 2);
    assert_eq!(finished.excluded_by_plan, report.excluded_by_plan);
    assert!(!fs::read_to_string(&output).unwrap().contains("# Demo"));
}

#[test]
fn a_history_that_cannot_be_opened_ends_the_run_with_that_error() {
    let source = fixture_project();
    let root = canonical(&source);
    let dest = tempfile::tempdir().unwrap();
    let output = dest.path().join("dump.md");
    let since = SingleFileOptions {
        scope: SingleFileScope::LastExport,
        ..SingleFileOptions::default()
    };
    let finished = run_single_file(
        "run-broken",
        &root,
        &output,
        &Config::default(),
        &since,
        || Err(CommandError::new("the history is unreadable")),
        &|_| {},
        &CancellationToken::new(),
    );
    assert!(!finished.ok);
    assert!(!finished.cancelled);
    assert_eq!(finished.error.as_deref(), Some("the history is unreadable"));
    assert!(!output.exists());
}
