//! Planning, the tree and the string rendering: all must describe the very bytes an
//! export writes.

use std::fs;
use std::path::Path;

use codepack_core::CancellationToken;
use codepack_core::config::Config;
use codepack_tokens::estimate_tokens_fallback;

use super::*;
use crate::single_file::{CLIPBOARD_MAX_BYTES, plan_single_file, render_single_file_to_string};

fn job<'a>(
    root: &'a Path,
    config: &'a Config,
    options: &'a SingleFileOptions,
) -> SingleFileJob<'a> {
    SingleFileJob {
        source_root: root,
        config,
        options,
        previous_snapshot: None,
    }
}

fn every_option_combination() -> Vec<SingleFileOptions> {
    let mut all = Vec::new();
    for format in [SingleFileFormat::Markdown, SingleFileFormat::Text] {
        for path_style in [PathStyle::Relative, PathStyle::Absolute] {
            for safety_mode in ["safe", "balanced", "full"] {
                for include_tree in [false, true] {
                    for split_max_tokens in [None, Some(1), Some(40), Some(100_000)] {
                        all.push(SingleFileOptions {
                            format,
                            path_style,
                            safety_mode: safety_mode.to_string(),
                            include_tree,
                            split_max_tokens,
                            ..SingleFileOptions::default()
                        });
                    }
                }
            }
        }
    }
    all
}

#[test]
fn the_plan_is_exact_for_every_combination_of_options() {
    let source = project();
    let config = Config::default();
    for options in every_option_combination() {
        let dest = tempfile::tempdir().unwrap();
        let job = job(source.path(), &config, &options);
        let cancel = CancellationToken::new();

        let plan = plan_single_file(&job, &cancel).unwrap();
        let outcome =
            export_single_file(&job, &dest.path().join("o.md"), &|_, _| {}, &cancel).unwrap();

        let on_disk: u64 = outcome
            .output_paths
            .iter()
            .map(|path| fs::metadata(path).unwrap().len())
            .sum();
        assert_eq!(plan.total_bytes, on_disk, "{options:?}");
        assert_eq!(outcome.output_bytes, on_disk, "{options:?}");
        assert_eq!(plan.parts, outcome.output_paths.len(), "{options:?}");
        assert_eq!(plan.estimated_tokens, estimate_tokens_fallback(on_disk));
        assert_eq!(outcome.estimated_tokens, plan.estimated_tokens);
        assert_eq!(plan.files.len(), outcome.files_written);
        assert_eq!(plan.skipped_binary, outcome.skipped_binary);
        assert_eq!(plan.excluded_by_plan, outcome.excluded_by_plan);
        assert_eq!(plan.redacted_substitutions, outcome.redacted_substitutions);
        assert_eq!(plan.warnings, outcome.warnings, "{options:?}");
    }
}

#[test]
fn planning_writes_nothing_and_lists_source_sizes() {
    let source = project();
    let before = names(source.path());
    let config = Config::default();
    let options = SingleFileOptions::default();

    let plan = plan_single_file(
        &job(source.path(), &config, &options),
        &CancellationToken::new(),
    )
    .unwrap();

    assert_eq!(names(source.path()), before);
    let listed: Vec<(&str, u64)> = plan
        .files
        .iter()
        .map(|file| (file.relative_path.as_str(), file.size_bytes))
        .collect();
    assert_eq!(
        listed,
        [("config.yaml", 31), ("README.md", 7), ("src/main.rs", 13)]
    );
    let main = "\n## `src/main.rs`\n\n```rust\nfn main() {}\n```\n";
    assert_eq!(
        plan.files[2].tokens,
        estimate_tokens_fallback(main.len() as u64)
    );
    assert_eq!(plan.skipped_binary, 1);
    assert_eq!(plan.excluded_by_plan, 1, ".env");
    assert_eq!(plan.parts, 1);
}

#[test]
fn the_tree_opens_the_document_and_names_only_what_follows() {
    let source = project();
    let config = Config::default();
    for format in [SingleFileFormat::Markdown, SingleFileFormat::Text] {
        let options = SingleFileOptions {
            format,
            include_tree: true,
            ..SingleFileOptions::default()
        };
        let text = render_single_file_to_string(
            &job(source.path(), &config, &options),
            CLIPBOARD_MAX_BYTES,
            &CancellationToken::new(),
        )
        .unwrap()
        .text;

        let name = source.path().file_name().unwrap().to_string_lossy();
        let tree = format!("{name}/\n├── src/\n│   └── main.rs\n├── config.yaml\n└── README.md\n");
        let heading = match format {
            SingleFileFormat::Markdown => "## Project tree\n",
            SingleFileFormat::Text => &"=".repeat(80),
        };
        assert!(text.starts_with(heading), "{text}");
        assert!(text.contains(&tree), "{text}");
        assert!(!text.contains("logo.png"), "a skipped binary is not listed");
        assert!(!text.contains(".env"), "an excluded file is not listed");
    }
}

#[test]
fn the_string_is_the_file_and_stops_at_its_cap() {
    let source = project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.md");
    let config = Config::default();
    let options = SingleFileOptions {
        include_tree: true,
        ..SingleFileOptions::default()
    };
    let job = job(source.path(), &config, &options);
    let cancel = CancellationToken::new();
    export_single_file(&job, &out, &|_, _| {}, &cancel).unwrap();
    let written = fs::read_to_string(&out).unwrap();
    let length = written.len() as u64;

    let rendered = render_single_file_to_string(&job, length, &cancel).unwrap();

    assert_eq!(rendered.text, written);
    assert_eq!(rendered.bytes, length);
    assert_eq!(rendered.estimated_tokens, estimate_tokens_fallback(length));
    let error = render_single_file_to_string(&job, length - 1, &cancel).unwrap_err();
    assert!(
        matches!(error, EngineError::SingleFileTooLarge { limit } if limit == length - 1),
        "{error:?}"
    );
}

#[test]
fn the_string_ignores_the_split_limit_and_says_so() {
    let source = project();
    let config = Config::default();
    let options = SingleFileOptions {
        split_max_tokens: Some(1),
        ..SingleFileOptions::default()
    };

    let rendered = render_single_file_to_string(
        &job(source.path(), &config, &options),
        CLIPBOARD_MAX_BYTES,
        &CancellationToken::new(),
    )
    .unwrap();

    assert_eq!(rendered.files_written, 3);
    assert!(rendered.text.contains("README.md"));
    assert_eq!(rendered.warnings.len(), 1, "{:?}", rendered.warnings);
    assert!(rendered.warnings[0].contains("one document"));
}

#[test]
fn a_zero_split_limit_and_a_cancelled_token_are_refused() {
    let source = project();
    let config = Config::default();
    let zero = SingleFileOptions {
        split_max_tokens: Some(0),
        ..SingleFileOptions::default()
    };
    let error = plan_single_file(
        &job(source.path(), &config, &zero),
        &CancellationToken::new(),
    )
    .unwrap_err();
    assert!(matches!(error, EngineError::ZeroSplitLimit), "{error:?}");

    let cancelled = CancellationToken::new();
    cancelled.cancel();
    let options = SingleFileOptions::default();
    let error = plan_single_file(&job(source.path(), &config, &options), &cancelled).unwrap_err();
    assert!(matches!(error, EngineError::Cancelled), "{error:?}");
}

#[test]
fn the_results_serialize_under_the_documented_names() {
    let source = project();
    let config = Config::default();
    let options = SingleFileOptions::default();
    let plan = plan_single_file(
        &job(source.path(), &config, &options),
        &CancellationToken::new(),
    )
    .unwrap();

    let json = serde_json::to_value(&plan).unwrap();

    for key in [
        "files",
        "total_bytes",
        "estimated_tokens",
        "parts",
        "skipped_binary",
        "skipped_too_large",
        "skipped_unreadable",
        "excluded_by_plan",
        "warnings",
    ] {
        assert!(json.get(key).is_some(), "{key} missing from {json}");
    }
    for key in ["relative_path", "size_bytes", "tokens"] {
        assert!(json["files"][0].get(key).is_some(), "{key}");
    }
    for (scope, spelled) in [
        (SingleFileScope::All, "\"all\""),
        (SingleFileScope::Uncommitted, "\"uncommitted\""),
        (SingleFileScope::LastExport, "\"last_export\""),
    ] {
        assert_eq!(serde_json::to_string(&scope).unwrap(), spelled);
        assert_eq!(
            serde_json::from_str::<SingleFileScope>(spelled).unwrap(),
            scope
        );
    }
    assert_eq!(
        serde_json::to_string(&SingleFileFormat::Text).unwrap(),
        "\"txt\""
    );
}

/// The webview's request object, spelled as the front ends send it.
#[test]
fn the_options_deserialize_from_the_request_object() {
    let request = serde_json::json!({
        "format": "txt",
        "path_style": "absolute",
        "safety_mode": "balanced",
        "include_tree": true,
        "split_max_tokens": 5000,
        "scope": "last_export",
        "file_overrides": { "src/main.rs": false }
    });

    let options: SingleFileOptions = serde_json::from_value(request).unwrap();

    assert_eq!(
        options,
        SingleFileOptions {
            format: SingleFileFormat::Text,
            path_style: PathStyle::Absolute,
            safety_mode: "balanced".to_string(),
            include_tree: true,
            split_max_tokens: Some(5000),
            scope: SingleFileScope::LastExport,
            file_overrides: [("src/main.rs".to_string(), false)].into_iter().collect(),
        }
    );
    let empty: SingleFileOptions =
        serde_json::from_value(serde_json::json!({ "split_max_tokens": null })).unwrap();
    assert_eq!(empty, SingleFileOptions::default());
    assert!(
        serde_json::from_value::<SingleFileOptions>(serde_json::json!({ "scope": "yesterday" }))
            .is_err()
    );
}
