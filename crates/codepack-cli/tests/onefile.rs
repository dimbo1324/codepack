use std::path::Path;
use std::process::{Command, Output};

struct Sandbox {
    home: tempfile::TempDir,
    project: tempfile::TempDir,
}

impl Sandbox {
    fn new() -> Self {
        let project = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(project.path().join("src")).unwrap();
        std::fs::write(project.path().join("src/main.py"), "print('hello')\n").unwrap();
        std::fs::write(project.path().join(".env"), "API_KEY=fake-0001\n").unwrap();
        Self {
            home: tempfile::tempdir().unwrap(),
            project,
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_codepack"))
            .args(args)
            .env("HOME", self.home.path())
            .env("APPDATA", self.home.path())
            .env("LOCALAPPDATA", self.home.path())
            .env("USERPROFILE", self.home.path())
            .env("XDG_CONFIG_HOME", self.home.path())
            .output()
            .unwrap()
    }

    fn project(&self) -> &str {
        self.project.path().to_str().unwrap()
    }

    fn desktop(&self) -> &Path {
        self.home.path()
    }

    fn write(&self, name: &str, content: &str) {
        std::fs::write(self.project.path().join(name), content).unwrap();
    }

    /// `--json onefile <project>` plus `extra`, with its parsed report.
    fn onefile_json(&self, extra: &[&str]) -> serde_json::Value {
        let mut args = vec!["--json", "onefile", self.project()];
        args.extend_from_slice(extra);
        let output = self.run(&args);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn commit(&self) {
        let repository = git2::Repository::init(self.project.path()).unwrap();
        let mut index = repository.index().unwrap();
        index
            .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let tree = repository.find_tree(index.write_tree().unwrap()).unwrap();
        let who = git2::Signature::now("Test", "test@example.local").unwrap();
        repository
            .commit(Some("HEAD"), &who, &who, "seed", &tree, &[])
            .unwrap();
    }
}

fn listed(report: &serde_json::Value) -> Vec<&str> {
    report["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["relative_path"].as_str().unwrap())
        .collect()
}

#[test]
fn onefile_defaults_to_markdown_on_the_desktop() {
    let sandbox = Sandbox::new();
    std::fs::create_dir(sandbox.desktop().join("Desktop")).unwrap();
    let output = sandbox.run(&["onefile", sandbox.project()]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");

    let name = format!(
        "{}-source.md",
        sandbox
            .project
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
    );
    let written = sandbox.desktop().join("Desktop").join(name);
    let text = std::fs::read_to_string(&written).unwrap();
    assert!(text.contains("## `src/main.py`"), "{text}");
    assert!(
        !text.contains("fake-0001"),
        ".env must be excluded in safe mode"
    );
}

#[test]
fn onefile_json_reports_counts_and_honours_txt() {
    let sandbox = Sandbox::new();
    let out = sandbox.home.path().join("dump.txt");
    let output = sandbox.run(&[
        "--json",
        "onefile",
        sandbox.project(),
        "--out",
        out.to_str().unwrap(),
        "--format",
        "txt",
        "--safe-mode",
        "full",
    ]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let payload = json.get("data").or(json.get("payload")).unwrap_or(&json);
    assert_eq!(payload["format"], "txt", "{json}");
    assert_eq!(payload["files_written"], 2, "{json}");
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(text.contains("FILE: src/main.py"));
    assert!(text.contains("fake-0001"), "full mode keeps everything");
}

#[test]
fn onefile_refuses_to_write_into_the_project() {
    let sandbox = Sandbox::new();
    let inside = sandbox.project.path().join("dump.md");
    let output = sandbox.run(&[
        "onefile",
        sandbox.project(),
        "--out",
        inside.to_str().unwrap(),
    ]);
    assert_ne!(output.status.code(), Some(0));
    assert!(!inside.exists());
}

#[test]
fn a_dry_run_reports_the_files_and_estimate_and_writes_nothing() {
    let sandbox = Sandbox::new();
    let out = sandbox.home.path().join("dump.md");

    let report = sandbox.onefile_json(&["--dry-run", "--out", out.to_str().unwrap()]);

    assert_eq!(report["command"], "onefile");
    assert_eq!(report["dry_run"], true);
    assert_eq!(report["scope"], "all");
    assert_eq!(listed(&report), ["src/main.py"]);
    assert_eq!(report["files"][0]["size_bytes"], 15);
    assert!(report["total_bytes"].as_u64().unwrap() > 15);
    assert!(report["estimated_tokens"].as_u64().unwrap() > 0);
    assert_eq!(report["parts"], 1);
    assert!(!out.exists());

    let written = sandbox.onefile_json(&["--out", out.to_str().unwrap()]);
    assert_eq!(written["dry_run"], false);
    assert_eq!(written["bytes"], report["total_bytes"]);
    assert_eq!(written["estimated_tokens"], report["estimated_tokens"]);
}

#[test]
fn tree_and_split_write_numbered_parts_and_report_every_path() {
    let sandbox = Sandbox::new();
    sandbox.write("src/other.py", "print('other')\n");
    let out = sandbox.home.path().join("dump.md");

    let report = sandbox.onefile_json(&[
        "--tree",
        "--split-tokens",
        "1",
        "--out",
        out.to_str().unwrap(),
    ]);

    let outputs: Vec<&str> = report["outputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|path| path.as_str().unwrap())
        .collect();
    assert_eq!(report["parts"], 3, "{report}");
    for (index, path) in outputs.iter().enumerate() {
        assert!(
            path.ends_with(&format!("dump.part{}.md", index + 1)),
            "{path}"
        );
    }
    assert!(!out.exists());
    let first = std::fs::read_to_string(outputs[0]).unwrap();
    assert!(first.starts_with("## Project tree"), "{first}");
    assert!(!report["warnings"].as_array().unwrap().is_empty());
}

#[test]
fn changed_uncommitted_limits_the_document_to_git_changes() {
    let sandbox = Sandbox::new();
    sandbox.commit();
    sandbox.write("src/added.py", "y = 2\n");

    let report = sandbox.onefile_json(&["--changed", "uncommitted", "--dry-run"]);

    assert_eq!(report["scope"], "uncommitted");
    assert_eq!(listed(&report), ["src/added.py"]);

    // `--diff` is the same request in the export's own words.
    let through_diff = sandbox.onefile_json(&["--diff", "uncommitted", "--dry-run"]);
    assert_eq!(listed(&through_diff), ["src/added.py"]);
}

#[test]
fn changed_last_export_uses_the_snapshot_a_real_export_recorded() {
    let sandbox = Sandbox::new();
    let before = sandbox.onefile_json(&["--changed", "last-export", "--dry-run"]);
    assert_eq!(listed(&before), ["src/main.py"]);
    assert!(
        before["warnings"][0]
            .as_str()
            .unwrap()
            .contains("no earlier successful export"),
        "{before}"
    );

    let bundles = tempfile::tempdir().unwrap();
    let exported = sandbox.run(&[
        "export",
        sandbox.project(),
        "--out",
        bundles.path().to_str().unwrap(),
    ]);
    assert_eq!(exported.status.code(), Some(0), "{exported:?}");
    sandbox.write("src/later.py", "z = 3\n");

    let after = sandbox.onefile_json(&["--changed", "last-export", "--dry-run"]);

    assert_eq!(after["scope"], "last_export");
    assert_eq!(listed(&after), ["src/later.py"]);
    assert!(after["warnings"].as_array().unwrap().is_empty(), "{after}");
}

#[test]
fn include_and_exclude_choose_files_without_beating_the_safety_mode() {
    let sandbox = Sandbox::new();
    sandbox.write(".exportignore", "*.log\n");
    sandbox.write("trace.log", "trace\n");

    let report = sandbox.onefile_json(&[
        "--include",
        "trace.log",
        "--include",
        ".env",
        "--exclude",
        "./src/main.py",
        "--dry-run",
    ]);

    let files = listed(&report);
    assert!(files.contains(&"trace.log"), "{files:?}");
    assert!(!files.contains(&"src/main.py"), "{files:?}");
    assert!(!files.contains(&".env"), "{files:?}");
    assert!(
        report["warnings"][0]
            .as_str()
            .unwrap()
            .starts_with(".env stays excluded"),
        "{report}"
    );
}

#[test]
fn a_mistyped_or_contradictory_choice_and_a_typed_git_ref_are_refused() {
    let sandbox = Sandbox::new();
    for (extra, expected) in [
        (
            vec!["--exclude", "src/mian.py"],
            "not a file in the project",
        ),
        (vec!["--include", "../outside.txt"], "escapes the project"),
        (
            vec!["--include", "src/main.py", "--exclude", "src/main.py"],
            "both included and excluded",
        ),
        (
            vec!["--diff", "git-ref"],
            "cannot limit itself to a git ref",
        ),
    ] {
        let mut args = vec!["onefile", sandbox.project(), "--dry-run"];
        args.extend(extra.clone());

        let output = sandbox.run(&args);

        assert_eq!(output.status.code(), Some(1), "{extra:?}: {output:?}");
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains(expected), "{extra:?}: {message}");
    }
}

#[test]
fn the_human_dry_run_says_nothing_was_written_and_warns_on_stderr() {
    let sandbox = Sandbox::new();

    let output = sandbox.run(&[
        "onefile",
        sandbox.project(),
        "--dry-run",
        "--changed",
        "uncommitted",
    ]);

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(report.contains("nothing was written"), "{report}");
    assert!(report.contains("src/main.py"), "{report}");
    let notes = String::from_utf8_lossy(&output.stderr);
    assert!(notes.contains("warning: Git changes"), "{notes}");
}
