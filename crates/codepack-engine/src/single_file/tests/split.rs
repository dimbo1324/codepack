//! Splitting by a token limit.

use std::fs;
use std::path::{Path, PathBuf};

use codepack_core::CancellationToken;
use codepack_tokens::estimate_tokens_fallback;

use super::*;

/// Four files whose blocks are each a little over 100 bytes.
fn even_project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a", "b", "c", "d"] {
        fs::write(
            dir.path().join(format!("{name}.txt")),
            format!("{}\n", name.repeat(99)),
        )
        .unwrap();
    }
    dir
}

fn split(limit: u64) -> SingleFileOptions {
    SingleFileOptions {
        split_max_tokens: Some(limit),
        ..SingleFileOptions::default()
    }
}

fn contents(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|path| fs::read_to_string(path).unwrap())
        .collect()
}

fn block(name: &str) -> String {
    format!("## `{name}.txt`\n\n```\n{}\n```\n", name.repeat(99))
}

fn part_names(directory: &Path, count: usize) -> Vec<PathBuf> {
    (1..=count)
        .map(|number| directory.join(format!("dump.part{number}.md")))
        .collect()
}

#[test]
fn whole_files_are_grouped_up_to_the_limit() {
    let source = even_project();
    let dest = tempfile::tempdir().unwrap();
    // Room for two blocks and their separator, not for three.
    let limit = estimate_tokens_fallback((block("a").len() * 2 + 1) as u64);

    let outcome = run(source.path(), &dest.path().join("dump.md"), &split(limit));

    assert_eq!(outcome.output_paths, part_names(dest.path(), 2));
    assert_eq!(outcome.output_path, outcome.output_paths[0]);
    assert_eq!(
        contents(&outcome.output_paths),
        [
            format!("{}\n{}", block("a"), block("b")),
            format!("{}\n{}", block("c"), block("d")),
        ]
    );
    for text in contents(&outcome.output_paths) {
        assert!(estimate_tokens_fallback(text.len() as u64) <= limit);
    }
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    assert_eq!(names(dest.path()), ["dump.part1.md", "dump.part2.md"]);
}

#[test]
fn an_oversized_file_gets_its_own_part_and_is_never_cut() {
    let source = even_project();
    let huge = "z".repeat(4000);
    fs::write(source.path().join("bb.txt"), &huge).unwrap();
    let dest = tempfile::tempdir().unwrap();
    let limit = estimate_tokens_fallback((block("a").len() * 2 + 1) as u64);

    let outcome = run(source.path(), &dest.path().join("dump.md"), &split(limit));

    let parts = contents(&outcome.output_paths);
    assert_eq!(parts.len(), 3, "{parts:?}");
    assert_eq!(parts[0], format!("{}\n{}", block("a"), block("b")));
    assert_eq!(parts[1], format!("## `bb.txt`\n\n```\n{huge}\n```\n"));
    assert_eq!(parts[2], format!("{}\n{}", block("c"), block("d")));
    assert_eq!(outcome.warnings.len(), 1, "{:?}", outcome.warnings);
    assert!(outcome.warnings[0].starts_with("bb.txt alone is about"));
}

#[test]
fn the_tree_opens_the_first_part_only() {
    let source = even_project();
    let dest = tempfile::tempdir().unwrap();
    let options = SingleFileOptions {
        include_tree: true,
        ..split(estimate_tokens_fallback(block("a").len() as u64))
    };

    let outcome = run(source.path(), &dest.path().join("dump.md"), &options);

    let parts = contents(&outcome.output_paths);
    assert_eq!(parts.len(), 5, "the tree, then one file per part");
    assert!(parts[0].starts_with("## Project tree"), "{}", parts[0]);
    assert!(!parts[0].contains("```\naaa"), "{}", parts[0]);
    for (part, name) in parts[1..].iter().zip(["a", "b", "c", "d"]) {
        assert_eq!(*part, block(name));
    }
}

#[test]
fn a_split_that_fits_one_part_keeps_the_requested_name() {
    let source = even_project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.md");

    let outcome = run(source.path(), &out, &split(1_000_000));

    assert_eq!(outcome.output_paths, [out]);
    assert_eq!(names(dest.path()), ["dump.md"]);
}

#[test]
fn cancelling_mid_split_keeps_earlier_files_and_leaves_no_half_set() {
    let source = even_project();
    let dest = tempfile::tempdir().unwrap();
    for name in ["dump.md", "dump.part1.md", "dump.part2.md"] {
        fs::write(dest.path().join(name), "earlier").unwrap();
    }
    let cancel = CancellationToken::new();
    let cancel_after_three = cancel.clone();

    let error = export(
        source.path(),
        &dest.path().join("dump.md"),
        &split(1),
        &move |done, _| {
            if done == 3 {
                cancel_after_three.cancel();
            }
        },
        &cancel,
    )
    .unwrap_err();

    assert!(matches!(error, EngineError::Cancelled), "{error:?}");
    assert_eq!(
        names(dest.path()),
        ["dump.md", "dump.part1.md", "dump.part2.md"]
    );
    for name in names(dest.path()) {
        assert_eq!(
            fs::read_to_string(dest.path().join(name)).unwrap(),
            "earlier"
        );
    }
}

#[test]
fn a_set_that_cannot_be_completed_changes_nothing() {
    let source = even_project();
    let dest = tempfile::tempdir().unwrap();
    fs::write(dest.path().join("dump.part1.md"), "earlier").unwrap();
    fs::create_dir(dest.path().join("dump.part3.md")).unwrap();

    let error = export(
        source.path(),
        &dest.path().join("dump.md"),
        &split(1),
        &|_, _| {},
        &CancellationToken::new(),
    )
    .unwrap_err();

    assert!(matches!(error, EngineError::Io { .. }), "{error:?}");
    assert_eq!(names(dest.path()), ["dump.part1.md", "dump.part3.md"]);
    assert_eq!(
        fs::read_to_string(dest.path().join("dump.part1.md")).unwrap(),
        "earlier"
    );
}

#[test]
fn parts_left_from_an_earlier_longer_export_are_reported_not_deleted() {
    let source = even_project();
    let dest = tempfile::tempdir().unwrap();
    let out = dest.path().join("dump.md");
    let first = run(source.path(), &out, &split(1));
    assert_eq!(first.output_paths.len(), 4);
    assert!(first.warnings.iter().all(|w| !w.contains("earlier export")));

    let second = run(source.path(), &out, &split(1_000_000));

    let warning = second
        .warnings
        .iter()
        .find(|w| w.contains("earlier export"))
        .expect("a warning about the old parts");
    assert!(warning.contains("dump.part1.md") && warning.contains("dump.part4.md"));
    assert_eq!(names(dest.path()).len(), 5);
}

#[test]
fn splitting_into_the_project_is_refused_before_anything_is_written() {
    let source = even_project();
    let before = names(source.path());

    let error = export(
        source.path(),
        &source.path().join("dump.md"),
        &split(1),
        &|_, _| {},
        &CancellationToken::new(),
    )
    .unwrap_err();

    assert!(
        matches!(error, EngineError::OutputInsideSource { .. }),
        "{error:?}"
    );
    assert_eq!(names(source.path()), before);
}
