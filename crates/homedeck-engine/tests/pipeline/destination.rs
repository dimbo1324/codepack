//! Where a bundle may be written (invariant I2) and what it discloses about the machine.

use super::*;

/// Invariant I2 at the layer that defines it, not at one of the two shells.
///
/// Before audit No. 3 this check lived only in `homedeck-cli`, so the desktop — which
/// calls `run_export` directly — would happily stage a bundle inside the user's own
/// working tree, pick it up as a source on the next run, and, with
/// `keep_staging_folder = false`, recursively delete a directory inside their project.
#[test]
fn an_output_directory_inside_the_project_is_refused_and_nothing_is_written() {
    let source = tempfile::tempdir().unwrap();
    build_fixture(source.path());
    let db_dir = tempfile::tempdir().unwrap();
    let output = source.path().join("dist").join("bundles");

    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();
    let (tx, _rx) = homedeck_core::progress_channel();

    // `let ... else` rather than `expect_err`: `ExportOutcome` is deliberately not
    // `Debug`, and deriving it here would be a change to production code for a test.
    let Err(error) = run_export(
        &mut conn,
        source.path(),
        &output,
        &Config::default(),
        &HashMap::new(),
        &tx,
        &CancellationToken::new(),
    ) else {
        panic!("writing the bundle inside the source violates I2");
    };

    assert!(
        matches!(
            error,
            homedeck_engine::EngineError::OutputInsideSource { .. }
        ),
        "{error:?}"
    );
    // The refusal must not be the thing that breaks the invariant: no directory is left
    // behind inside the project, and the fixture is untouched.
    assert!(!source.path().join("dist").exists());
    let mut entries: Vec<String> = fs::read_dir(source.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    entries.sort();
    assert_eq!(
        entries,
        vec![".env", ".git", "README.md", "main.py", "tracked.txt"]
    );
}

/// The source root itself is the same violation with a shorter path.
#[test]
fn the_project_root_itself_is_refused_as_an_output_directory() {
    let source = tempfile::tempdir().unwrap();
    build_fixture(source.path());
    let db_dir = tempfile::tempdir().unwrap();

    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();
    let (tx, _rx) = homedeck_core::progress_channel();

    let Err(error) = run_export(
        &mut conn,
        source.path(),
        source.path(),
        &Config::default(),
        &HashMap::new(),
        &tx,
        &CancellationToken::new(),
    ) else {
        panic!("a project cannot be exported into itself");
    };
    assert!(
        matches!(
            error,
            homedeck_engine::EngineError::OutputInsideSource { .. }
        ),
        "{error:?}"
    );
}

/// Audit No. 21: `source_root` and `copied_root` carry the absolute paths of the machine
/// that produced the bundle — on Windows `C:\Users\<account name>\…`. With
/// `disclose_absolute_paths` off, no artifact may name the directory the export ran in.
#[test]
fn with_disclosure_off_no_artifact_names_the_machines_directories() {
    let source = tempfile::tempdir().unwrap();
    build_fixture(source.path());
    let output = tempfile::tempdir().unwrap();
    let db_dir = tempfile::tempdir().unwrap();

    let mut conn = homedeck_storage::open(&db_dir.path().join("homedeck.db")).unwrap();
    let config = Config {
        disclose_absolute_paths: false,
        keep_staging_folder: true,
        ..Config::default()
    };
    let (tx, _rx) = homedeck_core::progress_channel();

    let outcome = run_export(
        &mut conn,
        source.path(),
        output.path(),
        &config,
        &HashMap::new(),
        &tx,
        &CancellationToken::new(),
    )
    .unwrap();

    // The tempdir's own path is the stand-in for the account name: it is the machine
    // detail that must not travel, and it appears in every one of the four fields the
    // audit named.
    let secret_path = source.path().display().to_string();
    // JSON escapes a Windows separator, so `C:\Users\...` is written `C:\\Users\\...` and a
    // search for the raw spelling matches nothing in any `.json` artifact. This test
    // passed for that reason alone until it was checked against a real bundle, which
    // still carried the path in `28_export_plan.json`. Both spellings, therefore.
    let escaped_path = secret_path.replace('\\', "\\\\");
    // And a third spelling: an artifact that normalises separators writes
    // `C:/Users/...`, which matches neither of the two above. On Unix all three
    // collapse to one string, which is why both Unix runners could see a leak this
    // test could not (2026-09-06).
    let slashed_path = secret_path.replace('\\', "/");
    let mut offenders = Vec::new();
    for entry in walkdir::WalkDir::new(&outcome.paths.staging_dir)
        .into_iter()
        .flatten()
    {
        if !entry.file_type().is_file() {
            continue;
        }
        // Only what homedeck writes: a copied source file is the user's own content, and
        // this setting is not about rewriting that.
        let relative = entry
            .path()
            .strip_prefix(&outcome.paths.staging_dir)
            .unwrap();
        let is_copied_source = relative.starts_with(&outcome.paths.project_name);
        if is_copied_source {
            continue;
        }
        let Ok(text) = fs::read_to_string(entry.path()) else {
            continue;
        };
        // The offending line, not just the file name: this assertion is read from a CI
        // annotation on two platforms this machine cannot run, and "some artifact leaks"
        // costs a whole round to turn into "this line does".
        if let Some(line) = text.lines().find(|line| {
            line.contains(&secret_path)
                || line.contains(&escaped_path)
                || line.contains(&slashed_path)
        }) {
            offenders.push(format!("{} — {}", relative.display(), line.trim()));
        }
    }

    assert!(
        offenders.is_empty(),
        "these artifacts still name the export machine's directories: {offenders:?}"
    );

    // And the fields are still there, with the project's name in them — the contract is
    // kept, only the value changed.
    let profile =
        fs::read_to_string(&outcome.paths.project_profile_file).expect("the profile is written");
    let parsed: serde_json::Value = serde_json::from_str(&profile).unwrap();
    assert!(
        parsed["source_root"].as_str().unwrap().starts_with('<'),
        "{}",
        parsed["source_root"]
    );
    assert!(parsed["copied_root"].as_str().unwrap().starts_with('<'));
}
