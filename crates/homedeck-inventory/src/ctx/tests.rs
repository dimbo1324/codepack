use std::fs;
use std::time::Duration;

use homedeck_core::CancellationToken;

use super::*;
use crate::exec::SystemRunner;

/// A result folder in a temporary directory, and what a `Ctx` needs around it.
pub(crate) struct Fixture {
    pub dir: tempfile::TempDir,
    pub layout: Layout,
    pub options: InventoryOptions,
    pub cancel: CancellationToken,
}

impl Fixture {
    pub(crate) fn new(include_secrets: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path().join("result"));
        fs::create_dir_all(layout.root()).unwrap();
        Self {
            dir,
            layout,
            options: InventoryOptions {
                include_secrets,
                ..InventoryOptions::default()
            },
            cancel: CancellationToken::new(),
        }
    }

    pub(crate) fn env(&self) -> Env<'_> {
        Env {
            os: Os::current(),
            elevated: false,
            runner: &SystemRunner,
            layout: &self.layout,
            options: &self.options,
        }
    }
}

fn ctx_of<'a>(fixture: &'a Fixture, env: &'a Env<'a>) -> Ctx<'a> {
    Ctx::new(env, &fixture.cancel, Duration::from_secs(20))
}

#[test]
fn a_secret_is_dropped_when_secrets_are_not_included() {
    let fixture = Fixture::new(false);
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);

    let saved = ctx.secret_file("k.txt", "a key", &Secret::new("S3CRET-0001"));

    assert!(!saved);
    assert!(!fixture.layout.secrets().exists());
    let harvest = ctx.harvest();
    assert!(!harvest.text.contains("S3CRET-0001"));
    assert!(harvest.text.contains("withheld"));
}

#[test]
fn a_secret_lands_below_secrets_and_the_report_names_only_the_file() {
    let fixture = Fixture::new(true);
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);

    assert!(ctx.secret_file("sub/k.txt", "a key", &Secret::new("S3CRET-0002")));

    let harvest = ctx.harvest();
    assert!(!harvest.text.contains("S3CRET-0002"));
    assert!(harvest.text.contains("SECRETS/sub/k.txt"));
    let file = fixture.layout.secrets().join("sub").join("k.txt");
    assert!(fs::read_to_string(file).unwrap().contains("S3CRET-0002"));
    assert_eq!(harvest.secret_files.len(), 1);
}

#[test]
fn report_text_is_scrubbed_whatever_wrote_it() {
    let fixture = Fixture::new(false);
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);

    ctx.line("API_KEY=totally-fake-value-0001");
    ctx.line("proxy http://user:pw-0003@host:8080/");

    let text = ctx.harvest().text;
    assert!(!text.contains("totally-fake-value-0001"), "{text}");
    assert!(!text.contains("pw-0003"), "{text}");
}

#[test]
fn a_config_with_a_token_is_not_copied_into_the_readable_backup() {
    let fixture = Fixture::new(false);
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);
    let source = fixture.dir.path().join(".npmrc");
    fs::write(
        &source,
        "//registry.example/:_authToken=npm-fake-token-0004\n",
    )
    .unwrap();

    ctx.copy_config("configs", &source, "npmrc");

    assert!(!fixture.layout.backup("configs").join("npmrc").exists());
    assert!(!fixture.layout.secrets().exists());
    assert!(!ctx.harvest().text.contains("npm-fake-token-0004"));
}

#[test]
fn a_config_with_a_token_goes_to_secrets_when_they_are_included() {
    let fixture = Fixture::new(true);
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);
    let source = fixture.dir.path().join(".npmrc");
    fs::write(
        &source,
        "//registry.example/:_authToken=npm-fake-token-0005\n",
    )
    .unwrap();

    ctx.copy_config("configs", &source, "npmrc");

    assert!(
        fixture
            .layout
            .secrets()
            .join("configs")
            .join("npmrc")
            .is_file()
    );
    assert!(!fixture.layout.backup("configs").join("npmrc").exists());
}

#[test]
fn an_ordinary_config_is_copied() {
    let fixture = Fixture::new(false);
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);
    let source = fixture.dir.path().join(".gitconfig");
    fs::write(&source, "[user]\n\tname = Someone\n").unwrap();

    ctx.copy_config("configs", &source, "gitconfig");

    assert!(fixture.layout.backup("configs").join("gitconfig").is_file());
}

#[test]
fn a_file_over_the_size_limit_is_skipped_with_a_note() {
    let mut fixture = Fixture::new(false);
    fixture.options.max_file_bytes = 10;
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);
    let source = fixture.dir.path().join("big.txt");
    fs::write(&source, vec![b'a'; 100]).unwrap();

    let outcome = ctx.copy_file_to("misc", &source, None);

    assert_eq!(outcome, CopyOutcome::TooLarge(100));
    assert!(!fixture.layout.backup("misc").join("big.txt").exists());
    assert!(ctx.harvest().text.contains("over the size limit"));
}

#[test]
fn names_made_from_data_cannot_escape_the_backup_folder() {
    let fixture = Fixture::new(false);
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);

    assert!(ctx.write_backup("misc", "..\\..\\escape.txt", b"x"));

    assert!(!fixture.dir.path().join("escape.txt").exists());
    assert!(
        !fixture
            .layout
            .root()
            .parent()
            .unwrap()
            .join("escape.txt")
            .exists()
    );
    assert_eq!(ctx.harvest().artifacts.len(), 1);
}

#[test]
fn a_credential_holding_export_is_moved_or_removed() {
    let fixture = Fixture::new(false);
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);
    let directory = ctx.backup_dir("scheduled_tasks").unwrap();
    fs::write(directory.join("plain.xml"), "<Task/>").unwrap();
    fs::write(
        directory.join("leaky.xml"),
        "<Task>password=hunter2hunter2xyz</Task>",
    )
    .unwrap();

    ctx.triage_dir(&directory, "scheduled_tasks");

    assert!(directory.join("plain.xml").is_file());
    assert!(!directory.join("leaky.xml").exists());
    assert!(!fixture.layout.secrets().exists());
}

#[test]
fn a_data_file_loses_url_credentials_before_it_reaches_disk_or_the_combined_report() {
    let fixture = Fixture::new(false);
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);

    ctx.write_data_file(
        "packages",
        "freeze.txt",
        "private @ git+https://bob:tok-0001-secret@git.example/x.git\nplain==1.0\n",
    );

    let harvest = ctx.harvest();
    let path = harvest
        .combined
        .first()
        .expect("folded into the combined report");
    let written = fs::read_to_string(path).unwrap();
    assert!(!written.contains("tok-0001-secret"), "{written}");
    assert!(written.contains("@git.example/x.git") && written.contains("plain==1.0"));
}

#[test]
fn a_missing_expected_file_is_a_problem_and_a_present_one_is_adopted() {
    let fixture = Fixture::new(false);
    let env = fixture.env();
    let mut ctx = ctx_of(&fixture, &env);
    let present = fixture.dir.path().join("report.html");
    fs::write(&present, "x").unwrap();

    assert!(ctx.expect_file(&present, "report"));
    assert!(!ctx.expect_file(&fixture.dir.path().join("absent.html"), "energy report"));
    let empty = fixture.dir.path().join("empty.pow");
    fs::write(&empty, "").unwrap();
    assert!(!ctx.expect_file(&empty, "power plan"));

    let harvest = ctx.harvest();
    assert_eq!(harvest.artifacts, vec![present]);
    assert_eq!(harvest.problems.len(), 2);
    assert!(harvest.problems[0].starts_with("energy report"));
}

/// Remembers where each command was asked to run.
pub(crate) struct RecordingRunner {
    pub seen: std::sync::Mutex<Vec<Option<std::path::PathBuf>>>,
}

impl crate::exec::CommandRunner for RecordingRunner {
    fn run(
        &self,
        spec: &CommandSpec,
        _budget: Duration,
        _cancel: &CancellationToken,
    ) -> CommandOutput {
        self.seen.lock().unwrap().push(spec.cwd.clone());
        CommandOutput::failed(Outcome::NotFound)
    }
}

#[test]
fn a_command_runs_in_the_result_folder_unless_it_names_its_own_directory() {
    let fixture = Fixture::new(false);
    let runner = RecordingRunner {
        seen: std::sync::Mutex::new(Vec::new()),
    };
    let env = Env {
        os: Os::current(),
        elevated: false,
        runner: &runner,
        layout: &fixture.layout,
        options: &fixture.options,
    };
    let mut ctx = ctx_of(&fixture, &env);
    let mut own = CommandSpec::new("tool", &[] as &[&str]);
    own.cwd = Some(fixture.dir.path().to_path_buf());

    ctx.run(&CommandSpec::new("tool", &[] as &[&str]));
    ctx.run(&own);

    let seen = runner.seen.lock().unwrap();
    assert_eq!(seen[0].as_deref(), Some(fixture.layout.root()));
    assert_eq!(seen[1].as_deref(), Some(fixture.dir.path()));
}

#[test]
fn a_long_result_folder_does_not_become_the_working_directory() {
    let temp = Path::new(r"C:\Temp");
    let short = Path::new(r"C:\Users\me\Desktop\homedeck-inventory_PC_2026-11-30_10-00-00");
    assert_eq!(neutral_cwd(short, temp).as_deref(), Some(short));

    let long_name = format!(r"C:\{}", "d".repeat(250));
    let long = Path::new(&long_name);
    assert_eq!(neutral_cwd(long, temp).as_deref(), Some(temp));

    let long_temp_name = format!(r"C:\{}", "t".repeat(250));
    assert_eq!(neutral_cwd(long, Path::new(&long_temp_name)), None);
}
