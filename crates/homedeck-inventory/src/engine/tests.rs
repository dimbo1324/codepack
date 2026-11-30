use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::*;
use crate::catalog::Imp;
use crate::ctx::Secret;
use crate::error::SectionResult;
use crate::exec::CommandSpec;
use crate::model::Group;

const SECRET: &str = "S3CRET-VALUE-9f2a-xyz";

fn nothing(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.line("all fine");
    ctx.ok_step();
    Ok(())
}

fn leaky(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.secret_file("leak.txt", "a key", &Secret::new(SECRET));
    ctx.line("collected");
    Ok(())
}

fn prints_a_credential(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.line("API_KEY=totally-fake-value-0001");
    Ok(())
}

fn slow_spec() -> CommandSpec {
    if cfg!(windows) {
        CommandSpec::new("ping", &["-n", "30", "127.0.0.1"])
    } else {
        CommandSpec::new("sleep", &["30"])
    }
}

fn hangs(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.run(&slow_spec());
    ctx.check()
}

fn hangs_in_one_step(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show("slow", &slow_spec());
    Ok(())
}

fn panics(_: &mut Ctx<'_>) -> SectionResult {
    panic!("a collector bug");
}

fn fails(_: &mut Ctx<'_>) -> SectionResult {
    Err(SectionError::failed("it did not work"))
}

fn def(id: &'static str, imp: Option<Imp>) -> SectionDef {
    SectionDef {
        id,
        title: id,
        group: Group::System,
        timeout: Duration::from_secs(20),
        imp,
        unavailable: "no equivalent here",
    }
}

fn code(id: &'static str, run: crate::catalog::Run, need: AdminNeed) -> SectionDef {
    def(id, Some(Imp::Code(run, need)))
}

fn setup(defs: Vec<SectionDef>, elevated: bool) -> Setup<'static> {
    Setup {
        os: Os::current(),
        elevated,
        runner: &SystemRunner,
        defs,
        dirs: None,
    }
}

fn options(destination: &Path) -> InventoryOptions {
    InventoryOptions {
        destination: Some(destination.to_path_buf()),
        ..InventoryOptions::default()
    }
}

fn all_files(root: &Path) -> Vec<std::path::PathBuf> {
    walkdir::WalkDir::new(root)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .map(walkdir::DirEntry::into_path)
        .collect()
}

fn run_it(
    defs: Vec<SectionDef>,
    options: &InventoryOptions,
    elevated: bool,
    cancel: &CancellationToken,
) -> (Result<InventoryReport>, Vec<InventoryProgress>) {
    let events = Mutex::new(Vec::new());
    let result = run_with(&setup(defs, elevated), options, cancel, &|event| {
        events.lock().unwrap().push(event);
    });
    (result, events.into_inner().unwrap())
}

#[test]
fn the_result_folder_has_the_documented_shape() {
    let out = tempfile::tempdir().unwrap();
    let (result, events) = run_it(
        vec![code("alpha", nothing, AdminNeed::No), def("beta", None)],
        &options(out.path()),
        true,
        &CancellationToken::new(),
    );
    let report = result.unwrap();

    let folder = Path::new(&report.folder);
    let name = folder.file_name().unwrap().to_string_lossy();
    assert!(name.starts_with("homedeck-inventory_"), "{name}");
    assert_eq!(
        folder.parent().unwrap(),
        homedeck_core::canonicalize_existing(out.path()).unwrap()
    );
    for file in [
        "README.txt",
        "Summary.txt",
        "Full_Report.txt",
        "Combined_Report.txt",
        "report.json",
        "sections/01_alpha.txt",
        "sections/02_beta.txt",
    ] {
        assert!(folder.join(file).is_file(), "missing {file}");
    }
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(folder.join("report.json")).unwrap()).unwrap();
    assert_eq!(json["schema_version"], SCHEMA_VERSION);
    assert_eq!(json["sections"][0]["status"], "ok");
    assert_eq!(json["sections"][1]["status"], "unavailable");
    assert!(!report.folder.starts_with(r"\\?\"));
    assert_eq!(events.len(), 4, "start and finish for each section");
}

#[test]
fn a_section_with_no_equivalent_is_recorded_as_such_and_never_faked() {
    let out = tempfile::tempdir().unwrap();
    let (result, _) = run_it(
        vec![def("beta", None)],
        &options(out.path()),
        true,
        &CancellationToken::new(),
    );
    let report = result.unwrap();

    assert_eq!(report.sections[0].status, Status::Unavailable);
    let file =
        fs::read_to_string(Path::new(&report.folder).join(&report.sections[0].file)).unwrap();
    assert!(file.contains("no equivalent here"));
}

#[test]
fn a_secret_stays_in_secrets_and_nowhere_else() {
    let out = tempfile::tempdir().unwrap();
    let mut opts = options(out.path());
    opts.include_secrets = true;
    let (result, events) = run_it(
        vec![code("leaky", leaky, AdminNeed::No)],
        &opts,
        true,
        &CancellationToken::new(),
    );
    let report = result.unwrap();
    let folder = Path::new(&report.folder);

    let secrets = folder.join("SECRETS");
    for file in all_files(folder) {
        let text = fs::read_to_string(&file).unwrap_or_default();
        if file.starts_with(&secrets) && file.file_name().unwrap() == "leak.txt" {
            assert!(text.contains(SECRET));
        } else {
            assert!(
                !text.contains(SECRET),
                "secret leaked into {}",
                file.display()
            );
        }
    }
    assert!(secrets.join("README.txt").is_file());
    assert_eq!(report.sections[0].secret_files, ["SECRETS/leak.txt"]);
    assert!(!format!("{events:?}").contains(SECRET));
}

#[test]
fn without_the_option_no_secret_is_written_anywhere() {
    let out = tempfile::tempdir().unwrap();
    let (result, events) = run_it(
        vec![code("leaky", leaky, AdminNeed::No)],
        &options(out.path()),
        true,
        &CancellationToken::new(),
    );
    let report = result.unwrap();
    let folder = Path::new(&report.folder);

    assert!(!folder.join("SECRETS").exists());
    for file in all_files(folder) {
        let text = fs::read_to_string(&file).unwrap_or_default();
        assert!(!text.contains(SECRET), "{}", file.display());
    }
    assert!(!format!("{events:?}").contains(SECRET));
}

#[test]
fn a_credential_printed_by_a_collector_is_redacted_in_every_file() {
    let out = tempfile::tempdir().unwrap();
    let (result, _) = run_it(
        vec![code("printer", prints_a_credential, AdminNeed::No)],
        &options(out.path()),
        true,
        &CancellationToken::new(),
    );
    let report = result.unwrap();
    for file in all_files(Path::new(&report.folder)) {
        let text = fs::read_to_string(&file).unwrap_or_default();
        assert!(
            !text.contains("totally-fake-value-0001"),
            "{}",
            file.display()
        );
    }
}

#[test]
fn a_section_that_needs_admin_is_skipped_with_its_reason_when_not_elevated() {
    let out = tempfile::tempdir().unwrap();
    let (result, _) = run_it(
        vec![
            code("needs_admin", nothing, AdminNeed::Required),
            code("some_admin", nothing, AdminNeed::Partial),
            code("free", nothing, AdminNeed::No),
        ],
        &options(out.path()),
        false,
        &CancellationToken::new(),
    );
    let report = result.unwrap();

    assert_eq!(report.sections[0].status, Status::Skipped);
    assert!(
        report.sections[0]
            .reason
            .as_deref()
            .unwrap()
            .contains("administrator")
    );
    assert_eq!(report.sections[1].status, Status::Ok);
    assert_eq!(report.sections[2].status, Status::Ok);
    assert_eq!(report.counts.skipped, 1);
}

#[test]
fn declining_to_continue_without_admin_refuses_the_run_before_writing_anything() {
    let out = tempfile::tempdir().unwrap();
    let mut opts = options(out.path());
    opts.continue_without_admin = false;
    let (result, events) = run_it(
        vec![code("free", nothing, AdminNeed::No)],
        &opts,
        false,
        &CancellationToken::new(),
    );

    assert!(matches!(result, Err(InventoryError::AdministratorDeclined)));
    assert!(events.is_empty());
    assert_eq!(fs::read_dir(out.path()).unwrap().count(), 0);
}

#[test]
fn an_elevated_run_may_decline_to_continue_without_admin_freely() {
    let out = tempfile::tempdir().unwrap();
    let mut opts = options(out.path());
    opts.continue_without_admin = false;
    let (result, _) = run_it(
        vec![code("free", nothing, AdminNeed::No)],
        &opts,
        true,
        &CancellationToken::new(),
    );
    assert!(result.is_ok());
}

#[test]
fn an_unknown_section_name_is_refused() {
    let out = tempfile::tempdir().unwrap();
    let mut opts = options(out.path());
    opts.sections = vec!["nope".to_string()];
    let (result, _) = run_it(
        vec![code("free", nothing, AdminNeed::No)],
        &opts,
        true,
        &CancellationToken::new(),
    );
    assert!(matches!(result, Err(InventoryError::UnknownSection(name)) if name == "nope"));
}

#[test]
fn only_the_named_sections_run() {
    let out = tempfile::tempdir().unwrap();
    let mut opts = options(out.path());
    opts.sections = vec!["b".to_string()];
    let (result, _) = run_it(
        vec![
            code("a", nothing, AdminNeed::No),
            code("b", nothing, AdminNeed::No),
        ],
        &opts,
        true,
        &CancellationToken::new(),
    );
    let report = result.unwrap();
    assert_eq!(report.sections.len(), 1);
    assert_eq!(report.sections[0].id, "b");
}

#[test]
fn one_failing_or_panicking_section_does_not_stop_the_run() {
    let out = tempfile::tempdir().unwrap();
    let (result, _) = run_it(
        vec![
            code("bad", fails, AdminNeed::No),
            code("boom", panics, AdminNeed::No),
            code("good", nothing, AdminNeed::No),
        ],
        &options(out.path()),
        true,
        &CancellationToken::new(),
    );
    let report = result.unwrap();

    assert_eq!(report.sections[0].status, Status::Failed);
    assert_eq!(
        report.sections[0].reason.as_deref(),
        Some("it did not work")
    );
    assert_eq!(report.sections[1].status, Status::Failed);
    assert_eq!(report.sections[2].status, Status::Ok);
}

#[test]
fn a_command_that_outlives_its_section_budget_is_killed_and_the_section_times_out() {
    let out = tempfile::tempdir().unwrap();
    let mut opts = options(out.path());
    opts.section_timeouts.insert("hang".to_string(), 1);
    opts.section_timeouts.insert("hang_one".to_string(), 1);
    let started = Instant::now();
    let (result, _) = run_it(
        vec![
            code("hang", hangs, AdminNeed::No),
            code("hang_one", hangs_in_one_step, AdminNeed::No),
            code("after", nothing, AdminNeed::No),
        ],
        &opts,
        true,
        &CancellationToken::new(),
    );
    let report = result.unwrap();

    assert_eq!(report.sections[0].status, Status::TimedOut);
    assert_eq!(report.sections[1].status, Status::TimedOut);
    assert_eq!(report.sections[2].status, Status::Ok);
    assert!(started.elapsed() < Duration::from_secs(25));
}

#[test]
fn a_run_cancelled_before_it_starts_runs_nothing_and_records_every_section() {
    let out = tempfile::tempdir().unwrap();
    let cancel = CancellationToken::new();
    cancel.cancel();
    let (result, events) = run_it(
        vec![
            code("a", nothing, AdminNeed::No),
            code("b", nothing, AdminNeed::No),
        ],
        &options(out.path()),
        true,
        &cancel,
    );
    let report = result.unwrap();

    assert!(report.cancelled);
    assert!(
        report
            .sections
            .iter()
            .all(|s| s.status == Status::Cancelled)
    );
    assert!(events.is_empty());
}

#[test]
fn cancelling_during_a_command_stops_it_and_skips_the_rest() {
    let out = tempfile::tempdir().unwrap();
    let cancel = CancellationToken::new();
    let trigger = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        trigger.cancel();
    });
    let started = Instant::now();
    let (result, _) = run_it(
        vec![
            code("hang", hangs, AdminNeed::No),
            code("after", nothing, AdminNeed::No),
        ],
        &options(out.path()),
        true,
        &cancel,
    );
    let report = result.unwrap();

    assert_eq!(report.sections[0].status, Status::Cancelled);
    assert_eq!(report.sections[1].status, Status::Cancelled);
    assert!(report.cancelled);
    assert!(started.elapsed() < Duration::from_secs(25));
}

#[test]
fn progress_names_each_section_start_and_finish_in_order() {
    let out = tempfile::tempdir().unwrap();
    let (_, events) = run_it(
        vec![
            code("a", nothing, AdminNeed::No),
            code("b", nothing, AdminNeed::No),
        ],
        &options(out.path()),
        true,
        &CancellationToken::new(),
    );
    let shape: Vec<_> = events
        .iter()
        .map(|e| (e.index, e.total, e.id.as_str(), e.phase))
        .collect();
    assert_eq!(
        shape,
        [
            (1, 2, "a", Phase::Started),
            (1, 2, "a", Phase::Finished),
            (2, 2, "b", Phase::Started),
            (2, 2, "b", Phase::Finished),
        ]
    );
    assert_eq!(events[1].status, Some(Status::Ok));
}

#[test]
fn two_runs_in_the_same_second_never_share_a_folder() {
    let out = tempfile::tempdir().unwrap();
    let first = run_it(
        vec![code("a", nothing, AdminNeed::No)],
        &options(out.path()),
        true,
        &CancellationToken::new(),
    )
    .0
    .unwrap();
    let second = run_it(
        vec![code("a", nothing, AdminNeed::No)],
        &options(out.path()),
        true,
        &CancellationToken::new(),
    )
    .0
    .unwrap();
    assert_ne!(first.folder, second.folder);
}
