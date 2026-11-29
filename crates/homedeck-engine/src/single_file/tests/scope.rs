//! The scopes and the per-file choices.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use homedeck_core::CancellationToken;
use homedeck_core::config::Config;
use homedeck_diff::Snapshot;

use super::*;
use crate::single_file::plan_single_file;
use crate::single_file::report::SingleFilePlan;

fn plan_with(
    root: &Path,
    config: &Config,
    options: &SingleFileOptions,
    previous_snapshot: Option<&Snapshot>,
) -> SingleFilePlan {
    let job = SingleFileJob {
        source_root: root,
        config,
        options,
        previous_snapshot,
    };
    plan_single_file(&job, &CancellationToken::new()).unwrap()
}

fn plan(root: &Path, options: &SingleFileOptions) -> SingleFilePlan {
    plan_with(root, &Config::default(), options, None)
}

fn paths(plan: &SingleFilePlan) -> Vec<&str> {
    plan.files
        .iter()
        .map(|file| file.relative_path.as_str())
        .collect()
}

fn scoped(scope: SingleFileScope) -> SingleFileOptions {
    SingleFileOptions {
        scope,
        ..SingleFileOptions::default()
    }
}

fn with_overrides(options: SingleFileOptions, overrides: &[(&str, bool)]) -> SingleFileOptions {
    SingleFileOptions {
        file_overrides: overrides
            .iter()
            .map(|(path, include)| ((*path).to_string(), *include))
            .collect(),
        ..options
    }
}

fn commit_all(repository: &git2::Repository) {
    let mut index = repository.index().unwrap();
    index
        .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
        .unwrap();
    index.write().unwrap();
    let tree = repository.find_tree(index.write_tree().unwrap()).unwrap();
    let who = git2::Signature::now("Test", "test@example.local").unwrap();
    repository
        .commit(Some("HEAD"), &who, &who, "init", &tree, &[])
        .unwrap();
}

#[test]
fn uncommitted_holds_only_modified_and_new_files() {
    let source = project();
    let repository = git2::Repository::init(source.path()).unwrap();
    commit_all(&repository);
    let options = scoped(SingleFileScope::Uncommitted);

    let clean = plan(source.path(), &options);
    assert!(clean.files.is_empty(), "{:?}", paths(&clean));
    assert!(
        clean.warnings.iter().any(|w| w.contains("no file matches")),
        "{:?}",
        clean.warnings
    );

    fs::write(source.path().join("src/main.rs"), "fn main() { run() }\n").unwrap();
    fs::write(source.path().join("src/new.rs"), "fn run() {}\n").unwrap();
    let changed = plan(source.path(), &options);

    assert_eq!(paths(&changed), ["src/main.rs", "src/new.rs"]);
    assert_eq!(changed.excluded_by_scope, 3, "two text files and the image");
    assert!(changed.warnings.is_empty(), "{:?}", changed.warnings);
}

#[test]
fn uncommitted_works_for_a_project_inside_a_larger_repository() {
    let outer = tempfile::tempdir().unwrap();
    let repository = git2::Repository::init(outer.path()).unwrap();
    let root = outer.path().join("apps").join("web");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/kept.ts"), "1\n").unwrap();
    commit_all(&repository);
    fs::write(root.join("src/new.ts"), "2\n").unwrap();
    fs::write(outer.path().join("elsewhere.ts"), "3\n").unwrap();

    let result = plan(&root, &scoped(SingleFileScope::Uncommitted));

    assert_eq!(paths(&result), ["src/new.ts"]);
}

#[test]
fn uncommitted_outside_git_includes_everything_with_a_warning() {
    let source = project();

    let result = plan(source.path(), &scoped(SingleFileScope::Uncommitted));

    assert_eq!(result.files.len(), 3);
    assert_eq!(result.warnings.len(), 1, "{:?}", result.warnings);
    assert!(result.warnings[0].contains("Git changes could not be read"));
}

#[test]
fn last_export_compares_with_the_snapshot_and_without_one_includes_everything() {
    let source = project();
    let config = Config::default();
    let options = scoped(SingleFileScope::LastExport);

    let first = plan_with(source.path(), &config, &options, None);
    assert_eq!(first.files.len(), 3);
    assert_eq!(first.warnings.len(), 1, "{:?}", first.warnings);
    assert!(first.warnings[0].contains("no earlier successful export"));

    let baseline = homedeck_diff::snapshot_project(
        source.path(),
        &HashSet::new(),
        &homedeck_scanner::should_consider_text_file,
        &CancellationToken::new(),
    )
    .unwrap();
    fs::write(source.path().join("README.md"), "# Changed\n").unwrap();
    fs::write(source.path().join("added.txt"), "new\n").unwrap();
    let second = plan_with(source.path(), &config, &options, Some(&baseline));

    assert_eq!(paths(&second), ["added.txt", "README.md"]);
    assert_eq!(second.excluded_by_scope, 3, "two text files and the image");
    assert!(second.warnings.is_empty(), "{:?}", second.warnings);
}

/// The scope is the selection; a baseline or a configured diff mode does not narrow
/// `all`.
#[test]
fn all_means_all_whatever_the_configuration_says() {
    let source = project();
    let repository = git2::Repository::init(source.path()).unwrap();
    commit_all(&repository);
    let config = Config {
        diff_export_mode: "uncommitted".to_string(),
        ..Config::default()
    };

    let result = plan_with(
        source.path(),
        &config,
        &SingleFileOptions::default(),
        Some(&Snapshot::default()),
    );

    assert_eq!(result.files.len(), 3);
    assert_eq!(result.excluded_by_scope, 0);
}

#[test]
fn per_file_choices_add_and_remove_files() {
    let source = project();
    fs::write(source.path().join(".exportignore"), "*.log\n").unwrap();
    fs::write(source.path().join("debug.log"), "trace\n").unwrap();
    let options = with_overrides(
        SingleFileOptions::default(),
        &[("debug.log", true), ("src/main.rs", false)],
    );

    let result = plan(source.path(), &options);

    let listed = paths(&result);
    assert!(listed.contains(&"debug.log"), "{listed:?}");
    assert!(!listed.contains(&"src/main.rs"), "{listed:?}");
}

#[test]
fn a_per_file_choice_also_applies_inside_a_narrowed_scope() {
    let source = project();
    let repository = git2::Repository::init(source.path()).unwrap();
    commit_all(&repository);
    fs::write(source.path().join("src/new.rs"), "fn run() {}\n").unwrap();
    fs::write(source.path().join("other.txt"), "x\n").unwrap();
    let options = with_overrides(
        scoped(SingleFileScope::Uncommitted),
        &[("README.md", true), ("other.txt", false)],
    );

    let result = plan(source.path(), &options);

    assert_eq!(paths(&result), ["README.md", "src/new.rs"]);
}

/// The archive export's precedence, matched: an inclusion beats ignore rules and never
/// the safety mode, which has the last word on credential files.
#[test]
fn an_inclusion_never_gets_a_credential_file_past_the_safety_mode() {
    let source = project();
    for safety_mode in ["safe", "balanced"] {
        let options = with_overrides(
            SingleFileOptions {
                safety_mode: safety_mode.to_string(),
                ..SingleFileOptions::default()
            },
            &[(".env", true)],
        );

        let result = plan(source.path(), &options);

        assert!(!paths(&result).contains(&".env"), "{safety_mode}");
        assert_eq!(result.warnings.len(), 1, "{:?}", result.warnings);
        assert!(
            result.warnings[0].starts_with(&format!(
                ".env stays excluded by the {safety_mode} safety mode"
            )),
            "{:?}",
            result.warnings
        );
    }

    let full = with_overrides(
        SingleFileOptions {
            safety_mode: "full".to_string(),
            ..SingleFileOptions::default()
        },
        &[(".env", true)],
    );
    let result = plan(source.path(), &full);
    assert!(paths(&result).contains(&".env"));
    assert!(result.warnings.is_empty());
}
