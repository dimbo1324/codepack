//! Behaviour of the walk, the plan and its renderers through the public API only.

use std::fs;
use std::path::{Path, PathBuf};

use homedeck_core::CancellationToken;
use homedeck_scanner::{
    ExportIgnoreRules, ExportPlan, IgnoredDirMatcher, ScanOptions, ScannerError, build_export_plan,
    no_safety_classification, walk_project, watched_directories, write_export_plan_files,
};

fn touch(root: &Path, relative: &str, body: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

fn plan_with(root: &Path, options: &ScanOptions) -> ExportPlan {
    let rules = ExportIgnoreRules::from_project_and_config(root, options);
    build_export_plan(
        root,
        options,
        &rules,
        &no_safety_classification,
        &CancellationToken::new(),
    )
    .unwrap()
}

fn included(plan: &ExportPlan) -> Vec<&str> {
    plan.included_files
        .iter()
        .map(|file| file.relative_path.as_str())
        .collect()
}

fn cancelled() -> CancellationToken {
    let token = CancellationToken::new();
    token.cancel();
    token
}

#[test]
fn walk_of_an_empty_directory_yields_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let outcome = walk_project(
        dir.path(),
        &IgnoredDirMatcher::new(Vec::new()),
        &CancellationToken::new(),
        |_| None,
    )
    .unwrap();
    assert!(outcome.files.is_empty());
    assert!(outcome.skipped_dirs.is_empty());
}

#[test]
fn walk_lists_files_before_subdirectories_with_uppercased_name_order() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "zeta.txt", "");
    touch(dir.path(), "Alpha.txt", "");
    touch(dir.path(), "sub/inner.txt", "");
    touch(dir.path(), "_private.txt", "");
    touch(dir.path(), "main.txt", "");
    let outcome = walk_project(
        dir.path(),
        &IgnoredDirMatcher::new(Vec::new()),
        &CancellationToken::new(),
        |_| None,
    )
    .unwrap();
    let names: Vec<String> = outcome
        .files
        .iter()
        .map(|file| file.relative_path.to_string_lossy().replace('\\', "/"))
        .collect();
    assert_eq!(
        names,
        [
            "Alpha.txt",
            "main.txt",
            "zeta.txt",
            "_private.txt",
            "sub/inner.txt"
        ]
    );
}

#[test]
fn walk_records_file_sizes_in_bytes() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "a.txt", "12345");
    touch(dir.path(), "empty.txt", "");
    let outcome = walk_project(
        dir.path(),
        &IgnoredDirMatcher::new(Vec::new()),
        &CancellationToken::new(),
        |_| None,
    )
    .unwrap();
    let size_of = |name: &str| {
        outcome
            .files
            .iter()
            .find(|file| file.relative_path == Path::new(name))
            .unwrap()
            .size
    };
    assert_eq!(size_of("a.txt"), 5);
    assert_eq!(size_of("empty.txt"), 0);
}

#[test]
fn walk_extra_filter_reason_is_kept_and_prunes_the_directory() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "keep/a.txt", "");
    touch(dir.path(), "drop/b.txt", "");
    let outcome = walk_project(
        dir.path(),
        &IgnoredDirMatcher::new(Vec::new()),
        &CancellationToken::new(),
        |relative| (relative == Path::new("drop")).then(|| "rule says no".to_string()),
    )
    .unwrap();
    assert_eq!(outcome.files.len(), 1);
    assert_eq!(outcome.skipped_dirs.len(), 1);
    assert_eq!(outcome.skipped_dirs[0].relative_path, PathBuf::from("drop"));
    assert_eq!(
        outcome.skipped_dirs[0].reason.as_deref(),
        Some("rule says no")
    );
}

#[test]
fn walk_and_watch_report_cancellation() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "a.txt", "");
    touch(dir.path(), "d/b.txt", "");
    let matcher = IgnoredDirMatcher::new(Vec::new());
    let walked = walk_project(dir.path(), &matcher, &cancelled(), |_| None);
    assert!(matches!(walked, Err(ScannerError::Cancelled)));
    let watched = watched_directories(dir.path(), &matcher, &cancelled());
    assert!(matches!(watched, Err(ScannerError::Cancelled)));
}

#[test]
fn walking_a_missing_root_is_an_error_not_an_empty_result() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("nope");
    let walked = walk_project(
        &missing,
        &IgnoredDirMatcher::new(Vec::new()),
        &CancellationToken::new(),
        |_| None,
    );
    assert!(matches!(walked, Err(ScannerError::Walk { .. })));
    let watched = watched_directories(
        &missing,
        &IgnoredDirMatcher::new(Vec::new()),
        &CancellationToken::new(),
    );
    assert!(matches!(watched, Err(ScannerError::Walk { .. })));
}

#[test]
fn watched_directories_lists_root_and_surviving_subdirectories_only() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "src/deep/a.rs", "");
    touch(dir.path(), "node_modules/dep/index.js", "");
    touch(dir.path(), "target/debug/x", "");
    let matcher = IgnoredDirMatcher::new(vec!["target".to_string()]);
    let directories = watched_directories(dir.path(), &matcher, &CancellationToken::new()).unwrap();
    assert_eq!(directories[0], dir.path());
    let relative: Vec<String> = directories
        .iter()
        .skip(1)
        .map(|path| {
            path.strip_prefix(dir.path())
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    assert!(relative.contains(&"src".to_string()));
    assert!(relative.contains(&"src/deep".to_string()));
    assert!(!relative.iter().any(|path| path.starts_with("node_modules")));
    assert!(!relative.iter().any(|path| path.starts_with("target")));
}

#[test]
fn root_relative_ignore_entry_prunes_one_place_only() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "include/generated/a.h", "");
    touch(dir.path(), "src/generated/b.rs", "");
    let options = ScanOptions {
        extra_ignored_dirs: vec!["include/generated".to_string()],
        ..ScanOptions::default()
    };
    let plan = plan_with(dir.path(), &options);
    let files = included(&plan);
    assert!(files.iter().any(|path| path.ends_with("b.rs")), "{files:?}");
    assert!(!files.iter().any(|path| path.ends_with("a.h")), "{files:?}");
}

#[test]
fn glob_ignore_entry_prunes_matching_directory_names_at_any_depth() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "pkg/foo.egg-info/PKG-INFO", "");
    touch(dir.path(), "pkg/real.py", "");
    let options = ScanOptions {
        extra_ignored_dirs: vec!["*.egg-info".to_string()],
        ..ScanOptions::default()
    };
    let plan = plan_with(dir.path(), &options);
    let files = included(&plan);
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(files[0].ends_with("real.py"));
}

#[test]
fn ignored_directory_names_match_case_insensitively() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "Node_Modules/dep/index.js", "");
    touch(dir.path(), "app.js", "");
    let plan = plan_with(dir.path(), &ScanOptions::default());
    assert_eq!(included(&plan), ["app.js"]);
    assert!(
        plan.skipped_dirs
            .iter()
            .any(|dir| dir.contains("Node_Modules"))
    );
}

#[test]
fn plan_over_an_empty_project_is_empty_and_renders() {
    let dir = tempfile::tempdir().unwrap();
    let plan = plan_with(dir.path(), &ScanOptions::default());
    assert!(plan.included_files.is_empty());
    assert!(plan.excluded_files.is_empty());
    assert_eq!(plan.summary.included_count, 0);
    assert_eq!(plan.summary.estimated_included_bytes, 0);
    assert_eq!(plan.summary.estimated_included_size, "0 B");

    let out = tempfile::tempdir().unwrap();
    let json_path = out.path().join("deep/plan.json");
    let md_path = out.path().join("other/plan.md");
    write_export_plan_files(&plan, &json_path, &md_path).unwrap();
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
    assert_eq!(json["summary"]["included_count"], 0);
    assert!(
        fs::read_to_string(&md_path)
            .unwrap()
            .starts_with("# Export Plan")
    );
}

#[test]
fn plan_with_a_cancelled_token_reports_cancellation() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "a.txt", "");
    let options = ScanOptions::default();
    let rules = ExportIgnoreRules::from_project_and_config(dir.path(), &options);
    let result = build_export_plan(
        dir.path(),
        &options,
        &rules,
        &no_safety_classification,
        &cancelled(),
    );
    assert!(matches!(result, Err(ScannerError::Cancelled)));
}

#[test]
fn safety_classifier_exclusions_carry_reason_and_severity_but_rules_win_first() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "plain.txt", "x");
    touch(dir.path(), "secret.pem", "x");
    touch(dir.path(), "skipme.log", "x");
    let options = ScanOptions {
        custom_excluded_extensions: vec![".log".to_string()],
        ..ScanOptions::default()
    };
    let rules = ExportIgnoreRules::from_project_and_config(dir.path(), &options);
    let classifier = |path: &Path| {
        let name = path.to_string_lossy();
        (name.ends_with(".pem") || name.ends_with(".log"))
            .then(|| ("looks like a key".to_string(), "critical".to_string()))
    };
    let plan = build_export_plan(
        dir.path(),
        &options,
        &rules,
        &classifier,
        &CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(included(&plan), ["plain.txt"]);
    let pem = plan
        .excluded_files
        .iter()
        .find(|file| file.relative_path == "secret.pem")
        .unwrap();
    assert_eq!(pem.reason, "looks like a key");
    assert_eq!(pem.severity, "critical");
    let log = plan
        .excluded_files
        .iter()
        .find(|file| file.relative_path == "skipme.log")
        .unwrap();
    assert_eq!(
        log.severity, "medium",
        "rule exclusion is decided before safety"
    );
    assert_ne!(log.reason, "looks like a key");
    assert_eq!(plan.sensitive_warnings().len(), 1);
}

#[test]
fn small_projects_report_no_large_files() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "small.txt", "x");
    let plan = plan_with(dir.path(), &ScanOptions::default());
    assert!(plan.large_files().is_empty());
}

#[test]
fn markdown_report_caps_the_listing_of_included_files() {
    let dir = tempfile::tempdir().unwrap();
    for index in 0..305 {
        touch(dir.path(), &format!("f{index:03}.txt"), "x");
    }
    let plan = plan_with(dir.path(), &ScanOptions::default());
    assert_eq!(plan.summary.included_count, 305);
    let out = tempfile::tempdir().unwrap();
    let md_path = out.path().join("plan.md");
    write_export_plan_files(&plan, &out.path().join("plan.json"), &md_path).unwrap();
    let markdown = fs::read_to_string(md_path).unwrap();
    assert!(markdown.contains("f000.txt"));
    assert!(markdown.contains("f299.txt"));
    assert!(
        !markdown.contains("f304.txt"),
        "files past the cut-off are summarised"
    );
    assert!(markdown.contains("305"));
}

#[test]
fn writing_the_plan_beneath_a_regular_file_is_a_write_error() {
    let dir = tempfile::tempdir().unwrap();
    let blocker = dir.path().join("blocker");
    fs::write(&blocker, "not a directory").unwrap();
    let plan = plan_with(dir.path(), &ScanOptions::default());
    let result = write_export_plan_files(
        &plan,
        &blocker.join("plan.json"),
        &dir.path().join("plan.md"),
    );
    assert!(matches!(result, Err(ScannerError::Write { .. })));
}

#[cfg(target_os = "linux")]
#[test]
fn non_utf8_and_backslash_names_are_excluded_with_a_reason() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "ok.txt", "x");
    fs::write(dir.path().join(OsStr::from_bytes(b"bad\xff.txt")), "x").unwrap();
    fs::write(dir.path().join("a\\b.txt"), "x").unwrap();
    let plan = plan_with(dir.path(), &ScanOptions::default());
    assert_eq!(included(&plan), ["ok.txt"]);
    assert_eq!(plan.excluded_files.len(), 2);
    assert!(
        plan.excluded_files
            .iter()
            .any(|file| file.reason.contains("not valid UTF-8"))
    );
    assert!(
        plan.excluded_files
            .iter()
            .any(|file| file.reason.contains("backslash"))
    );
    assert!(
        plan.excluded_files
            .iter()
            .all(|file| file.severity == "medium")
    );
}

#[test]
fn symlinked_files_are_dropped_silently() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "real.txt", "x");
    let link = dir.path().join("link.txt");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(dir.path().join("real.txt"), &link).is_ok();
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(dir.path().join("real.txt"), &link).is_ok();
    #[cfg(not(any(unix, windows)))]
    let made = false;
    if !made {
        eprintln!("skipping: this environment cannot create file symlinks");
        return;
    }
    let plan = plan_with(dir.path(), &ScanOptions::default());
    assert_eq!(included(&plan), ["real.txt"]);
    assert!(plan.excluded_files.is_empty());
}
