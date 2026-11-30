//! The whole report catalog against inputs the happy-path fixtures never reach: an
//! empty project, awkward file contents, a cancelled run and the Russian artifact
//! language. A report may say "nothing found"; it may not fail, panic or leave a file
//! empty.

use std::path::{Path, PathBuf};

use homedeck_core::CancellationToken;
use homedeck_core::config::Config;
use homedeck_reports::ReportContext;
use homedeck_reports::context::Inventory;
use homedeck_reports::plugin::{ReportJob, RunSummary, run_reports};
use homedeck_reports::plugins_json::write_report_plugins_json;
use homedeck_reports::project_profile::write_project_profile_json;
use homedeck_reports::reports::{
    group_a_jobs, group_b_jobs, group_c_jobs, group_d_jobs, group_e_jobs, group_f_jobs,
    group_g_finish_jobs, group_h_human_jobs,
};
use homedeck_scanner::{ExportIgnoreRules, ExportPlan, ScanOptions, build_export_plan};
use homedeck_security::scan_project;

fn all_jobs() -> Vec<ReportJob> {
    let mut jobs = Vec::new();
    jobs.extend(group_a_jobs());
    jobs.extend(group_b_jobs());
    jobs.extend(group_c_jobs());
    jobs.extend(group_d_jobs());
    jobs.extend(group_e_jobs());
    jobs.extend(group_f_jobs());
    jobs.extend(group_h_human_jobs());
    jobs.extend(group_g_finish_jobs());
    jobs
}

fn plan_of(root: &Path) -> ExportPlan {
    build_export_plan(
        root,
        &ScanOptions::default(),
        &ExportIgnoreRules::default(),
        &homedeck_scanner::no_safety_classification,
        &CancellationToken::new(),
    )
    .unwrap()
}

fn files_of(plan: &ExportPlan) -> Vec<PathBuf> {
    plan.included_files
        .iter()
        .map(|file| PathBuf::from(file.relative_path.replace('\\', "/")))
        .collect()
}

struct Outcome {
    summary: RunSummary,
    out: tempfile::TempDir,
}

fn run_catalog(root: &Path, config: &Config, cancel: &CancellationToken, profile: &str) -> Outcome {
    let plan = plan_of(root);
    let inventory = Inventory::from_plan(&plan);
    let scan = scan_project(root, &files_of(&plan), None, &CancellationToken::new()).unwrap();
    let ctx = ReportContext {
        source_root: root.to_path_buf(),
        staging_root: root.to_path_buf(),
        inventory: &inventory,
        plan: &plan,
        scan: Some(&scan),
        diff: None,
        config,
        cancel,
        profile,
    };
    let out = tempfile::tempdir().unwrap();
    let jobs = all_jobs();
    let summary = run_reports(&jobs, &ctx, out.path());
    write_report_plugins_json(&jobs, out.path()).unwrap();
    write_project_profile_json(&ctx, &out.path().join("PROJECT_PROFILE.json")).unwrap();
    Outcome { summary, out }
}

fn assert_clean(outcome: &Outcome) {
    assert!(
        outcome.summary.failed.is_empty(),
        "failed: {:?}",
        outcome.summary.failed
    );
    assert!(outcome.summary.diagnostic_write_failures.is_empty());
    assert!(!outcome.summary.succeeded.is_empty());
    assert!(outcome.out.path().join("REPORT_PLUGINS.json").is_file());
    let profile: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(outcome.out.path().join("PROJECT_PROFILE.json")).unwrap(),
    )
    .unwrap();
    assert!(profile.is_object());
    let mut errors = Vec::new();
    for entry in std::fs::read_dir(outcome.out.path()).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            if name.starts_with("ERROR_") {
                errors.push(name.clone());
            }
            assert!(
                std::fs::metadata(&path).unwrap().len() > 0,
                "{name} is empty"
            );
        }
    }
    assert!(errors.is_empty(), "diagnostic files: {errors:?}");
}

#[test]
fn an_empty_project_gets_every_report_without_a_failure() {
    let project = tempfile::tempdir().unwrap();
    let outcome = run_catalog(
        project.path(),
        &Config::default(),
        &CancellationToken::new(),
        "full",
    );
    assert_clean(&outcome);
}

#[test]
fn a_project_with_only_an_empty_file_is_reported_cleanly() {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("empty.py"), "").unwrap();
    let outcome = run_catalog(
        project.path(),
        &Config::default(),
        &CancellationToken::new(),
        "full",
    );
    assert_clean(&outcome);
}

#[test]
fn awkward_contents_do_not_break_any_report() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    std::fs::write(root.join("bom.py"), "\u{feff}print('bom')\r\nx = 1\r\n").unwrap();
    std::fs::write(root.join("latin1.txt"), b"caf\xe9 \xff\xfe broken utf8\n").unwrap();
    std::fs::write(
        root.join("one_line.js"),
        format!("var a = '{}';", "x".repeat(300_000)),
    )
    .unwrap();
    std::fs::write(root.join("package.json"), "{ this is not json").unwrap();
    std::fs::write(
        root.join("requirements.txt"),
        "\n\n# only comments\n==\n-e .\n",
    )
    .unwrap();
    std::fs::write(root.join("Dockerfile"), "FROM\n").unwrap();
    std::fs::write(root.join("docker-compose.yml"), ":\n  - [\n").unwrap();
    std::fs::write(root.join("файл с пробелами.md"), "# заголовок\n").unwrap();
    std::fs::write(root.join("binary.dat"), [0u8, 159, 146, 150, 0, 0]).unwrap();
    std::fs::create_dir_all(root.join("a/b/c/d/e/f/g")).unwrap();
    std::fs::write(root.join("a/b/c/d/e/f/g/deep.rs"), "fn main() {}\n").unwrap();
    std::fs::write(
        root.join("todo.rs"),
        "// TODO\n// FIXME:\n// TODO: \u{1F600} emoji\nfn f() {}\n",
    )
    .unwrap();
    let outcome = run_catalog(root, &Config::default(), &CancellationToken::new(), "full");
    assert_clean(&outcome);
}

#[test]
fn a_cancelled_token_stops_the_run_without_failures() {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("a.py"), "print(1)\n").unwrap();
    let cancel = CancellationToken::new();
    cancel.cancel();
    let outcome = run_catalog(project.path(), &Config::default(), &cancel, "full");
    assert!(outcome.summary.cancelled);
    assert!(outcome.summary.failed.is_empty());
    assert!(outcome.summary.succeeded.is_empty());
}

#[test]
fn restrictive_profiles_skip_jobs_instead_of_failing_them() {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("a.py"), "print(1)\n").unwrap();
    let full = run_catalog(
        project.path(),
        &Config::default(),
        &CancellationToken::new(),
        "full",
    );
    let minimal = run_catalog(
        project.path(),
        &Config::default(),
        &CancellationToken::new(),
        "minimal",
    );
    assert!(minimal.summary.failed.is_empty());
    assert!(!minimal.summary.skipped.is_empty());
    assert!(minimal.summary.succeeded.len() < full.summary.succeeded.len());
}

#[test]
fn the_russian_artifact_language_changes_text_but_never_fails_a_report() {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("a.py"), "print(1)\n").unwrap();
    let russian = Config {
        artifact_language: "ru".to_string(),
        ..Config::default()
    };
    let english = run_catalog(
        project.path(),
        &Config::default(),
        &CancellationToken::new(),
        "full",
    );
    let outcome = run_catalog(project.path(), &russian, &CancellationToken::new(), "full");
    assert_clean(&outcome);
    let mut differing = 0;
    for entry in std::fs::read_dir(english.out.path()).unwrap() {
        let path = entry.unwrap().path();
        let Some(name) = path.file_name() else {
            continue;
        };
        let other = outcome.out.path().join(name);
        if path.extension().is_some_and(|e| e == "txt" || e == "md")
            && other.is_file()
            && std::fs::read(&path).unwrap() != std::fs::read(&other).unwrap()
        {
            differing += 1;
        }
    }
    assert!(
        differing > 0,
        "the language setting reaches at least one artifact"
    );
}

#[test]
fn an_unknown_artifact_language_degrades_to_english() {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("a.py"), "print(1)\n").unwrap();
    let odd = Config {
        artifact_language: " Klingon ".to_string(),
        ..Config::default()
    };
    let english = run_catalog(
        project.path(),
        &Config::default(),
        &CancellationToken::new(),
        "full",
    );
    let outcome = run_catalog(project.path(), &odd, &CancellationToken::new(), "full");
    assert_clean(&outcome);
    for name in ["01_summary.txt", "02_file_statistics.txt"] {
        let left = std::fs::read_to_string(english.out.path().join(name)).unwrap();
        let right = std::fs::read_to_string(outcome.out.path().join(name)).unwrap();
        let strip = |text: &str| {
            text.lines()
                .filter(|line| !line.contains("Generated") && !line.contains("generated"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(strip(&left), strip(&right), "{name}");
    }
}
