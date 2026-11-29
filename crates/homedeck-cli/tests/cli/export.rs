//! `export`, `preview`, `explain`, configuration layering, budgets and presets.

use super::*;

#[test]
fn export_writes_an_archive_and_records_it_in_history() {
    let sandbox = Sandbox::new();
    let project = sandbox.project().display().to_string();
    let out = sandbox.out().display().to_string();

    let exported = sandbox.run(&["--json", "export", &project, "--out", &out]);
    assert_eq!(code(&exported), 0);

    let report = json(&exported);
    let archive = report["result_path"].as_str().expect("an archive path");
    assert!(Path::new(archive).is_file(), "{archive} should exist");

    let history = json(&sandbox.run(&["--json", "history"]));
    let runs = history["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0]["successful"], true);
    assert_eq!(runs[0]["run_id"], report["run_id"]);
}

/// Invariant I2, and the way the check itself used to break it (audit No. 13).
///
/// `resolve_output_root` ran `create_dir_all` *before* comparing the paths, so a refused
/// export still left `dist/bundles` inside the user's project — and inside their
/// `git status`.
#[test]
fn an_output_inside_the_project_is_refused_without_creating_the_directory() {
    let sandbox = Sandbox::new();
    let project = sandbox.project().display().to_string();
    let inside = sandbox.project().join("dist").join("bundles");

    let refused = sandbox.run(&["export", &project, "--out", &inside.display().to_string()]);

    assert_eq!(code(&refused), 1, "stderr = {}", stderr(&refused));
    assert!(
        stderr(&refused).contains("inside the project being exported"),
        "stderr = {}",
        stderr(&refused)
    );
    assert!(
        !sandbox.project().join("dist").exists(),
        "a refused export must not leave a directory inside the project"
    );
}

#[test]
fn an_exported_bundle_does_not_contain_the_secret_file() {
    // Invariant I3's whole promise, verified through the binary a user runs.
    let sandbox = Sandbox::new().with_secret();
    let exported = sandbox.run(&[
        "--json",
        "export",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
    ]);

    let report = json(&exported);
    let archive = report["result_path"].as_str().unwrap();
    let file = std::fs::File::open(archive).unwrap();
    let mut zip = zip::ZipArchive::new(file).unwrap();

    let names: Vec<String> = (0..zip.len())
        .map(|index| zip.by_index(index).unwrap().name().unwrap().to_string())
        .collect();
    assert!(
        !names.iter().any(|name| name.ends_with(".env")),
        "the bundle must not carry .env: {names:?}"
    );
}

#[test]
fn preview_reports_the_sensitive_file_without_writing_anything() {
    let sandbox = Sandbox::new().with_secret();
    let before = listing(sandbox.project());

    let output = sandbox.run(&[
        "--json",
        "preview",
        &sandbox.project().display().to_string(),
    ]);
    let report = json(&output);

    assert_eq!(code(&output), 0);
    let flagged = report["sensitive_exclusions"].as_array().unwrap();
    assert_eq!(flagged.len(), 1);
    assert!(flagged[0]["path"].as_str().unwrap().contains(".env"));

    assert_eq!(
        before,
        listing(sandbox.project()),
        "preview must not create or remove anything in the project"
    );
}

#[test]
fn preview_lists_files_only_when_asked() {
    let sandbox = Sandbox::new();
    let project = sandbox.project().display().to_string();

    let quiet = json(&sandbox.run(&["--json", "preview", &project]));
    assert!(quiet.get("files").is_none());

    let listed = json(&sandbox.run(&["--json", "preview", &project, "--list-files"]));
    assert!(!listed["files"].as_array().unwrap().is_empty());
}

#[test]
fn a_project_config_changes_behaviour_and_is_reported() {
    let sandbox = Sandbox::new()
        .with_secret()
        .project_config("safe_export_mode = \"full\"\n");

    let report = json(&sandbox.run(&[
        "--json",
        "preview",
        &sandbox.project().display().to_string(),
    ]));

    assert_eq!(report["safe_mode"], "full");
    assert!(
        report["sensitive_exclusions"]
            .as_array()
            .unwrap()
            .is_empty(),
        "in full mode nothing is excluded on safety grounds"
    );
    assert!(
        report["resolution"]["project_config"]
            .as_str()
            .unwrap()
            .ends_with(".homedeck.toml")
    );
}

#[test]
fn a_flag_overrides_the_project_config() {
    let sandbox = Sandbox::new().project_config("safe_export_mode = \"full\"\n");
    let report = json(&sandbox.run(&[
        "--json",
        "preview",
        &sandbox.project().display().to_string(),
        "--safe-mode",
        "safe",
    ]));
    assert_eq!(report["safe_mode"], "safe");
}

#[test]
fn a_broken_project_config_fails_loudly_rather_than_being_ignored() {
    let sandbox = Sandbox::new().project_config("safe_moed = \"safe\"\n");
    let output = sandbox.run(&["preview", &sandbox.project().display().to_string()]);

    assert_eq!(code(&output), 1);
    assert!(
        stderr(&output).contains(".homedeck.toml"),
        "the message must point at the file: {}",
        stderr(&output)
    );
}

#[test]
fn an_unknown_preset_is_rejected_and_names_the_real_ones() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "preview",
        &sandbox.project().display().to_string(),
        "--preset",
        "clade",
    ]);

    assert_eq!(code(&output), 1);
    let message = stderr(&output);
    assert!(message.contains("clade"));
    assert!(message.contains("available presets"));
}

#[test]
fn a_budget_drops_files_and_says_so() {
    let sandbox = Sandbox::new();
    for index in 0..8 {
        std::fs::write(
            sandbox.project().join(format!("filler_{index}.txt")),
            "x".repeat(4_000),
        )
        .unwrap();
    }

    let report = json(&sandbox.run(&[
        "--json",
        "preview",
        &sandbox.project().display().to_string(),
        "--budget",
        "2k",
    ]));

    assert!(
        report["dropped_by_budget"].as_u64().unwrap() > 0,
        "a 2k budget cannot fit 32k of filler: {report}"
    );
}

#[test]
fn explain_answers_for_an_included_file_and_exits_zero() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "--json",
        "explain",
        "src/main.py",
        &sandbox.project().display().to_string(),
    ]);

    assert_eq!(code(&output), 0);
    let report = json(&output);
    assert_eq!(report["verdict"], "included");
    assert_eq!(report["file"], "src\\main.py");
    assert_eq!(report["exists_on_disk"], true);
}

#[test]
fn explain_is_a_successful_answer_even_when_the_file_was_excluded() {
    // The whole reason `explain` exists: "it was excluded, here is the rule" is the
    // answer working, not a failure, so a script asking about a file must not have to
    // treat a non-zero exit as a normal case.
    let sandbox = Sandbox::new().with_secret();
    let output = sandbox.run(&[
        "--json",
        "explain",
        ".env",
        &sandbox.project().display().to_string(),
    ]);

    assert_eq!(code(&output), 0);
    let report = json(&output);
    assert_eq!(report["verdict"], "excluded");
    assert!(!report["reason"].as_str().unwrap().is_empty());
}

#[test]
fn explain_writes_nothing_into_the_source_project() {
    let sandbox = Sandbox::new();
    let before = listing(sandbox.project());
    let output = sandbox.run(&[
        "--json",
        "explain",
        "src/main.py",
        &sandbox.project().display().to_string(),
    ]);
    // Asserted before the tree comparison: a build where `explain` failed outright
    // would leave the tree untouched too, and pass an I2 test it never exercised.
    assert_eq!(code(&output), 0, "{}", stderr(&output));
    assert_eq!(json(&output)["verdict"], "included");
    assert_eq!(before, listing(sandbox.project()));
}

#[test]
fn a_mistyped_budget_that_looks_like_a_model_fails_at_resolution_not_at_parsing() {
    // Behaviour change worth pinning: `--budget lots` used to be a clap usage error
    // (exit 2). Now anything not digit- or sign-leading is a model name, so it is a
    // resolution failure (exit 1). Only values claiming to be numbers stay exit 2.
    let sandbox = Sandbox::new();
    let project = sandbox.project().display().to_string();

    assert_eq!(
        code(&sandbox.run(&["preview", &project, "--budget", "lots"])),
        1
    );
    assert_eq!(
        code(&sandbox.run(&["preview", &project, "--budget", "12kb"])),
        2
    );
}

#[test]
fn a_budget_named_by_model_resolves_through_the_table() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "--json",
        "preview",
        &sandbox.project().display().to_string(),
        "--budget",
        "Claude",
    ]);

    assert_eq!(code(&output), 0, "{}", stderr(&output));
    assert_eq!(json(&output)["resolution"]["budget_model"], "Claude");
}

#[test]
fn an_unknown_model_fails_by_name_rather_than_silently_running_unbudgeted() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "preview",
        &sandbox.project().display().to_string(),
        "--budget",
        "no-such-model-9f3b",
    ]);

    assert_eq!(code(&output), 1);
    let message = stderr(&output);
    assert!(message.contains("no-such-model-9f3b"), "{message}");
}

#[test]
fn the_pr_review_preset_is_selectable_from_the_command_line() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "--json",
        "preview",
        &sandbox.project().display().to_string(),
        "--preset",
        "PR Review",
    ]);

    assert_eq!(code(&output), 0, "{}", stderr(&output));
    let report = json(&output);
    assert_eq!(report["resolution"]["preset"], "PR Review");
    assert_eq!(report["profile"], "ai_review");
}

#[test]
fn an_export_whose_bundle_holds_critical_findings_exits_three() {
    // `scan`'s exit-3 path was covered; export's was not, and the CI acceptance step
    // only *tolerates* 3 rather than demonstrating it.
    let sandbox = Sandbox::new();
    // Inside a source file rather than a `.pem`: safe mode excludes a `.pem` outright,
    // so the bundle would be clean and exiting 0 would be right. What this test needs is
    // a critical finding in a file that really is exported.
    std::fs::write(
        sandbox.project().join("bootstrap.py"),
        "KEY = \"\"\"-----BEGIN RSA PRIVATE KEY-----\nnot-a-real-key\n\"\"\"\n",
    )
    .unwrap();

    let output = sandbox.run(&[
        "--json",
        "export",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
    ]);

    let report = json(&output);
    assert!(
        report["critical_findings"].as_u64().unwrap() > 0,
        "expected the PEM header to be reported: {report}"
    );
    assert_eq!(code(&output), 3);
}

#[test]
fn a_preset_is_applied_and_reported() {
    let sandbox = Sandbox::new();
    let report = json(&sandbox.run(&[
        "--json",
        "preview",
        &sandbox.project().display().to_string(),
        "--preset",
        "Security Audit",
    ]));

    assert_eq!(report["resolution"]["preset"], "Security Audit");
    assert_eq!(report["profile"], "security");
    assert_eq!(report["safe_mode"], "safe");
}

#[test]
fn an_unknown_profile_is_rejected_the_way_an_unknown_preset_is() {
    // Without validation, apply_custom_profile's legacy fallback turns a typo into a
    // *wider* export than the user asked for, while still reporting the typed name.
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "preview",
        &sandbox.project().display().to_string(),
        "--profile",
        "minimul",
    ]);

    assert_eq!(code(&output), 1);
    assert!(stderr(&output).contains("minimul"));
    assert!(stderr(&output).contains("available profiles"));
}

#[test]
fn a_diff_flag_reaches_the_plan() {
    let sandbox = Sandbox::new();
    let report = json(&sandbox.run(&[
        "--json",
        "preview",
        &sandbox.project().display().to_string(),
        "--diff",
        "uncommitted",
    ]));
    // The fixture is not a git repository, so homedeck-diff degrades to "all" and says
    // so; the point here is that the flag was carried into the plan at all.
    assert!(report["diff_mode"].is_string());
}

#[test]
fn the_default_output_location_never_lands_inside_the_project() {
    // Invariant I2. This defaulted to the current directory at first, which for the
    // documented `cd project && homedeck export` is the project itself: two runs left
    // two archives in the tree, and the second had to skip the first one's output as if
    // it were source.
    let sandbox = Sandbox::new();
    let before = listing(sandbox.project());

    let output = Command::new(binary())
        .args(["export", "--json"])
        .current_dir(sandbox.project())
        .env("HOME", sandbox.home.path())
        .env("APPDATA", sandbox.home.path())
        .env("LOCALAPPDATA", sandbox.home.path())
        .env("USERPROFILE", sandbox.home.path())
        .env("XDG_CONFIG_HOME", sandbox.home.path())
        .output()
        .unwrap();

    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    assert_eq!(
        before,
        listing(sandbox.project()),
        "the export wrote into the project it was exporting"
    );
}

#[test]
fn an_explicit_out_inside_the_project_is_refused() {
    let sandbox = Sandbox::new();
    let inside = sandbox.project().join("dist");
    let output = sandbox.run(&[
        "export",
        &sandbox.project().display().to_string(),
        "--out",
        &inside.display().to_string(),
    ]);

    assert_eq!(code(&output), 1);
    assert!(
        stderr(&output).contains("refusing"),
        "stderr:\n{}",
        stderr(&output)
    );
}
