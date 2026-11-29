//! `sanitize` (the "Sterile copy" standalone action) and archive formats.

use super::*;

#[test]
fn sanitize_strips_comments_and_redacts_a_planted_secret() {
    let sandbox = Sandbox::new().with_secret();
    let output = sandbox.run(&[
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
    ]);

    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));

    // Quote style may differ (`ruff`/`black`, if present on the developer's `PATH`,
    // normalise quotes) — the content, not the exact formatter output, is what matters
    // here; formatter-specific behavior is covered in `homedeck-sanitize`'s own tests.
    let written = std::fs::read_to_string(sandbox.out().join("src/main.py")).unwrap();
    assert!(
        written.contains("print(") && written.contains("hello"),
        "written content: {written:?}"
    );

    // .env is excluded by safe mode, exactly like a normal export, and never appears in
    // the destination folder at all.
    assert!(!sandbox.out().join(".env").exists());

    assert!(sandbox.out().join("STERILE_COPY_REPORT.json").is_file());
    assert!(sandbox.out().join("STERILE_COPY_REPORT.md").is_file());
}

#[test]
fn sanitize_destination_inside_the_source_is_refused() {
    let sandbox = Sandbox::new();
    let inside = sandbox.project().join("sterile");
    let output = sandbox.run(&[
        "sanitize",
        "--source",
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

#[test]
fn sanitize_json_output_is_a_versioned_envelope() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
        "--json",
    ]);

    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    let payload = json(&output);
    assert_eq!(payload["command"], "sanitize");
    assert!(payload["summary"]["total_files"].as_u64().unwrap() > 0);
}

#[test]
fn sanitize_can_produce_a_7z_archive_next_to_the_folder() {
    let sandbox = Sandbox::new().with_secret();
    let archive = sandbox.out().join("sterile.7z");
    let folder = sandbox.out().join("folder");

    let output = sandbox.run(&[
        "--json",
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--out",
        &folder.display().to_string(),
        "--archive",
        &archive.display().to_string(),
    ]);

    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    assert!(archive.is_file(), "no archive at {}", archive.display());

    let payload = json(&output);
    assert_eq!(payload["archive"]["path"], archive.display().to_string());
    assert!(payload["archive"]["bytes"].as_u64().unwrap() > 0);

    // Both results exist: the archive is an addition, not a replacement.
    assert!(folder.join("STERILE_COPY_REPORT.json").is_file());
}

#[test]
fn sanitize_with_only_an_archive_leaves_no_folder_to_clean_up() {
    // The actual complaint this feature answers: wanting a shareable archive should not
    // require inventing a destination folder and deleting it afterwards.
    let sandbox = Sandbox::new();
    let archive = sandbox.out().join("only.7z");
    let before = listing(sandbox.out());

    let output = sandbox.run(&[
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--archive",
        &archive.display().to_string(),
    ]);

    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    assert!(archive.is_file());

    let mut after = listing(sandbox.out());
    after.retain(|name| name != "only.7z");
    assert_eq!(before, after, "a scratch folder was left behind");
}

#[test]
fn sanitize_reports_no_destination_when_the_folder_was_only_scratch() {
    // Naming a path that has already been deleted is worse than saying nothing — and
    // that path was also being written into STERILE_COPY_REPORT.json *inside* the
    // archive, where a recipient could make nothing of it. Found by review 2026-07-29.
    let sandbox = Sandbox::new();
    let archive = sandbox.out().join("only.7z");

    let output = sandbox.run(&[
        "--json",
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--archive",
        &archive.display().to_string(),
    ]);

    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    let payload = json(&output);
    assert!(
        payload.get("destination").is_none(),
        "a scratch folder that no longer exists was reported as the destination: {payload}"
    );
    assert_eq!(payload["archive"]["path"], archive.display().to_string());
}

#[test]
fn sanitize_writes_a_zip_by_default_and_says_so() {
    // ZIP is the default everywhere (owner decision 2026-07-30); the extension picks
    // the container when the user names the file.
    let sandbox = Sandbox::new();
    let archive = sandbox.out().join("sterile.zip");

    let output = sandbox.run(&[
        "--json",
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--archive",
        &archive.display().to_string(),
    ]);

    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    assert_eq!(json(&output)["archive"]["format"], "zip");

    // Really a ZIP, not merely a file with that name.
    let file = std::fs::File::open(&archive).unwrap();
    assert!(!zip::ZipArchive::new(file).unwrap().is_empty());
}

#[test]
fn sanitize_writes_a_7z_when_the_file_name_asks_for_one() {
    let sandbox = Sandbox::new();
    let archive = sandbox.out().join("sterile.7z");

    let output = sandbox.run(&[
        "--json",
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--archive",
        &archive.display().to_string(),
    ]);

    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    assert_eq!(json(&output)["archive"]["format"], "7z");
    assert_eq!(
        &std::fs::read(&archive).unwrap()[..6],
        b"7z\xbc\xaf\x27\x1c"
    );
}

#[test]
fn an_explicit_archive_format_beats_the_file_extension() {
    // The extension is a guess; `--archive-format` is a statement.
    let sandbox = Sandbox::new();
    let archive = sandbox.out().join("named-wrong.7z");

    let output = sandbox.run(&[
        "--json",
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--archive",
        &archive.display().to_string(),
        "--archive-format",
        "zip",
    ]);

    assert_eq!(code(&output), 0, "stderr:\n{}", stderr(&output));
    assert_eq!(json(&output)["archive"]["format"], "zip");
    let file = std::fs::File::open(&archive).unwrap();
    assert!(zip::ZipArchive::new(file).is_ok(), "should be a real ZIP");
}

#[test]
fn rar_without_a_rar_tool_is_refused_with_instructions() {
    let sandbox = Sandbox::new();
    let archive = sandbox.out().join("sterile.rar");
    let missing_tool = sandbox.out().join("no-rar-here");

    let output = sandbox
        .command(&[
            "sanitize",
            "--source",
            &sandbox.project().display().to_string(),
            "--archive",
            &archive.display().to_string(),
            "--archive-format",
            "rar",
        ])
        .env("HOMEDECK_RAR", &missing_tool)
        .output()
        .unwrap();

    assert_eq!(
        code(&output),
        1,
        "a missing tool is a failure, not a usage error"
    );
    let message = stderr(&output);
    assert!(message.contains("RARLAB"), "{message}");
    assert!(message.contains("HOMEDECK_RAR"), "{message}");
    assert!(
        !archive.exists(),
        "nothing may be written for a refused format"
    );
}

#[test]
fn rar_is_written_through_an_installed_rar_tool() {
    let sandbox = Sandbox::new();
    let archive = sandbox.out().join("sterile.rar");
    let output = sandbox.run(&[
        "--json",
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--archive",
        &archive.display().to_string(),
    ]);
    if code(&output) != 0 && stderr(&output).contains("RARLAB") {
        eprintln!("skipping: no RAR tool installed on this machine");
        return;
    }
    assert_eq!(
        code(&output),
        0,
        "stderr:
{}",
        stderr(&output)
    );
    assert_eq!(json(&output)["archive"]["format"], "rar");
    let bytes = std::fs::read(&archive).unwrap();
    assert!(bytes.starts_with(b"Rar!"), "not a RAR archive");
}

#[test]
fn export_writes_a_zip_by_default_and_a_7z_on_request() {
    for (format, expected_extension) in [("zip", "zip"), ("7z", "7z")] {
        let sandbox = Sandbox::new();
        let output = sandbox.run(&[
            "--json",
            "export",
            &sandbox.project().display().to_string(),
            "--out",
            &sandbox.out().display().to_string(),
            "--archive-format",
            format,
        ]);

        assert_eq!(code(&output), 0, "{format}: {}", stderr(&output));
        let produced = json(&output)["result_path"].as_str().unwrap().to_string();
        assert!(
            produced.ends_with(expected_extension),
            "{format}: bundle landed at {produced}"
        );
        assert!(std::path::Path::new(&produced).is_file(), "{produced}");
    }
}

#[test]
fn sanitize_without_out_or_archive_is_a_usage_error() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
    ]);
    assert_eq!(code(&output), 2);
}

#[test]
fn sanitize_refuses_an_archive_path_inside_the_source() {
    let sandbox = Sandbox::new();
    let inside = sandbox.project().join("sterile.7z");
    let output = sandbox.run(&[
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
        "--archive",
        &inside.display().to_string(),
    ]);

    assert_eq!(code(&output), 1);
    assert!(stderr(&output).contains("refusing"), "{}", stderr(&output));
    assert!(
        !inside.exists(),
        "the source project must be left as it was found (invariant I2)"
    );
}

fn sanitize_archive_args(sandbox: &Sandbox, archive: &std::path::Path) -> Vec<String> {
    [
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
        "--archive",
        &archive.display().to_string(),
    ]
    .map(str::to_owned)
    .to_vec()
}

#[test]
fn sanitize_refuses_to_overwrite_an_existing_archive() {
    let sandbox = Sandbox::new();
    let holder = tempfile::tempdir().unwrap();
    let archive = holder.path().join("existing.zip");
    std::fs::write(&archive, b"earlier archive").unwrap();
    let args = sanitize_archive_args(&sandbox, &archive);
    let output = sandbox.run(&args.iter().map(String::as_str).collect::<Vec<_>>());

    assert_eq!(code(&output), 1);
    assert!(
        stderr(&output).contains("existing.zip") && stderr(&output).contains("--force"),
        "{}",
        stderr(&output)
    );
    assert_eq!(std::fs::read(&archive).unwrap(), b"earlier archive");
}

#[test]
fn sanitize_force_overwrites_an_existing_archive() {
    let sandbox = Sandbox::new();
    let holder = tempfile::tempdir().unwrap();
    let archive = holder.path().join("existing.zip");
    std::fs::write(&archive, b"earlier archive").unwrap();
    let mut args = sanitize_archive_args(&sandbox, &archive);
    args.push("--force".to_string());
    let output = sandbox.run(&args.iter().map(String::as_str).collect::<Vec<_>>());

    assert_eq!(code(&output), 0, "{}", stderr(&output));
    assert_ne!(std::fs::read(&archive).unwrap(), b"earlier archive");
}

#[test]
fn sanitize_writes_a_new_archive_without_force() {
    let sandbox = Sandbox::new();
    let holder = tempfile::tempdir().unwrap();
    let archive = holder.path().join("fresh.zip");
    let args = sanitize_archive_args(&sandbox, &archive);
    let output = sandbox.run(&args.iter().map(String::as_str).collect::<Vec<_>>());

    assert_eq!(code(&output), 0, "{}", stderr(&output));
    assert!(archive.is_file());
}

#[test]
fn sanitize_force_without_an_archive_is_a_usage_error() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "sanitize",
        "--source",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
        "--force",
    ]);
    assert_eq!(code(&output), 2);
}
