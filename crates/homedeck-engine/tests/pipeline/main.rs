//! End-to-end coverage for [`homedeck_engine::run_export`]: the full eight-step
//! pipeline, run once against a small fixture project with a real (tempdir-backed)
//! `homedeck-storage` database. Golden fixtures, the cancellation battery and the
//! performance test live in their own test crates; this one proves the wiring end to
//! end. Shared fixtures live here.

mod allowlist_and_cache;
mod destination;
mod export_run;
mod redaction_labels;

use std::collections::HashMap;
use std::fs;
use std::io::Read as _;
use std::path::Path;

use homedeck_core::CancellationToken;
use homedeck_core::config::Config;
use homedeck_engine::run_export;

fn init_git_repo(root: &Path) {
    let repo = git2::Repository::init(root).unwrap();
    fs::write(root.join("tracked.txt"), "hello from git\n").unwrap();
    let mut index = repo.index().unwrap();
    index
        .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
        .unwrap();
    index.write().unwrap();
    let tree_id = index.write_tree().unwrap();
    let tree = repo.find_tree(tree_id).unwrap();
    let signature = git2::Signature::now("Test", "test@example.local").unwrap();
    repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        "initial commit",
        &tree,
        &[],
    )
    .unwrap();
}

fn read_zip_entry(zip_path: &Path, name: &str) -> String {
    let file = fs::File::open(zip_path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut entry = archive.by_name(name).unwrap();
    let mut contents = String::new();
    entry.read_to_string(&mut contents).unwrap();
    contents
}

fn zip_entry_names(zip_path: &Path) -> Vec<String> {
    let file = fs::File::open(zip_path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    (0..archive.len())
        .map(|index| archive.by_index(index).unwrap().name().unwrap().to_string())
        .collect()
}

fn build_fixture(source: &Path) {
    fs::write(source.join("main.py"), "print('hello')\n").unwrap();
    fs::write(source.join("README.md"), "# Fixture project\n").unwrap();
    fs::write(source.join(".env"), "API_KEY=super-secret-value\n").unwrap();
    init_git_repo(source);
}

/// A project whose secret is *inside* a file the export keeps, so the finding survives
/// into the bundle and the allowlist has something to act on. A bare `.env` would not
/// do: safe mode drops it before the scanner ever looks.
fn project_with_a_reported_secret(source: &Path) {
    fs::write(source.join("main.py"), "print('hello')\n").unwrap();
    fs::write(
        source.join("settings.py"),
        "DATABASE_URL = \"postgres://user:hunter2hunter2@db.internal/app\"\n",
    )
    .unwrap();
    init_git_repo(source);
}

fn run_once(
    source: &Path,
    output: &Path,
    conn: &mut homedeck_storage::Connection,
) -> homedeck_engine::ExportOutcome {
    let config = Config {
        // Keep the staging folder so a test can read the reports the run wrote.
        keep_staging_folder: true,
        ..Config::default()
    };
    let cancel = CancellationToken::new();
    let (tx, _rx) = homedeck_core::progress_channel();
    let outcome = run_export(conn, source, output, &config, &HashMap::new(), &tx, &cancel).unwrap();
    drop(tx);
    outcome
}

fn fingerprint_of_first_finding(outcome: &homedeck_engine::ExportOutcome) -> String {
    let analytics = outcome.analytics.as_ref().expect("step 6 ran");
    let finding = analytics
        .scan_result
        .findings
        .first()
        .expect("the fixture must produce a finding");
    homedeck_security::allow::fingerprint_of(finding)
}
