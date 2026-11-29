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
