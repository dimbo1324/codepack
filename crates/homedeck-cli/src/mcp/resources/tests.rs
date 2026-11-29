use super::*;

/// The registry is process-wide, so these tests take a lock rather than racing each
/// other into one another's fixtures. Shared with `mcp::tests`, which reaches the
/// same registry through the protocol.
use super::test_guard as guard;

fn bundle() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("manifest.json"), "{\"ok\":true}").unwrap();
    std::fs::write(dir.path().join("INDEX.md"), "# index\n").unwrap();
    // Not an artifact a model can read; a path to it would be no use.
    std::fs::write(dir.path().join("bundle.zip"), [0u8, 1, 2]).unwrap();

    let insights = dir.path().join("reports").join("insights");
    std::fs::create_dir_all(&insights).unwrap();
    std::fs::write(insights.join("06_security_scan.json"), "{}").unwrap();
    std::fs::write(insights.join("01_summary.txt"), "summary\n").unwrap();

    // The copied project is deliberately not walked: those are the user's own files.
    let project = dir.path().join("project").join("src");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(project.join("notes.md"), "private\n").unwrap();

    dir
}

fn uris() -> Vec<String> {
    list()
        .into_iter()
        .map(|entry| entry["uri"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn a_bundle_s_reports_become_readable_and_nothing_else_does() {
    let _lock = guard();
    let dir = bundle();
    register_bundle(dir.path(), None);

    let listed = uris();
    assert!(listed.contains(&"homedeck://bundle/manifest.json".to_string()));
    assert!(listed.contains(&"homedeck://bundle/INDEX.md".to_string()));
    assert!(
        listed.contains(&"homedeck://bundle/reports/insights/06_security_scan.json".to_string())
    );
    // An archive is not a text artifact.
    assert!(!listed.iter().any(|uri| uri.ends_with("bundle.zip")));
    // And the user's own source tree is not this tool's output.
    assert!(!listed.iter().any(|uri| uri.contains("/project/")));
}

#[test]
fn a_registered_resource_reads_back_with_its_type() {
    let _lock = guard();
    let dir = bundle();
    register_bundle(dir.path(), None);

    let read_back = read("homedeck://bundle/reports/insights/01_summary.txt").unwrap();
    let entry = &read_back["contents"][0];
    assert_eq!(entry["text"], "summary\n");
    assert_eq!(entry["mimeType"], "text/plain");

    let json = read("homedeck://bundle/manifest.json").unwrap();
    assert_eq!(json["contents"][0]["mimeType"], "application/json");
}

/// The security property: a URI this session did not produce is refused, and refused
/// without touching the disk.
#[test]
fn an_unregistered_uri_is_refused() {
    let _lock = guard();
    let dir = bundle();
    register_bundle(dir.path(), None);

    for uri in [
        "file:///etc/passwd",
        "homedeck://bundle/../../secrets.txt",
        "homedeck://bundle/project/src/notes.md",
        "not even a uri",
    ] {
        let error = read(uri).unwrap_err();
        assert!(
            error.contains("not one of this session's resources"),
            "{uri}: {error}"
        );
    }
}

/// An earlier export's reports must not sit beside a newer one's, or an agent reads a
/// stale answer believing it read the current one.
#[test]
fn registering_a_second_bundle_replaces_the_first() {
    let _lock = guard();
    let first = bundle();
    register_bundle(first.path(), None);
    assert!(read("homedeck://bundle/INDEX.md").is_ok());

    let second = tempfile::tempdir().unwrap();
    std::fs::write(second.path().join("manifest.json"), "{}").unwrap();
    register_bundle(second.path(), None);

    assert!(read("homedeck://bundle/INDEX.md").is_err());
    assert!(read("homedeck://bundle/manifest.json").is_ok());
}

#[test]
fn a_directory_that_is_not_a_bundle_registers_nothing() {
    let _lock = guard();
    let empty = tempfile::tempdir().unwrap();
    register_bundle(empty.path(), None);
    assert!(list().is_empty());
}

#[test]
fn a_registered_file_that_has_since_gone_says_so() {
    let _lock = guard();
    let dir = bundle();
    register_bundle(dir.path(), None);
    std::fs::remove_file(dir.path().join("INDEX.md")).unwrap();

    let error = read("homedeck://bundle/INDEX.md").unwrap_err();
    assert!(error.contains("could not be read"), "{error}");
}

#[test]
fn every_listed_entry_carries_a_name_and_a_type() {
    let _lock = guard();
    let dir = bundle();
    register_bundle(dir.path(), None);

    for entry in list() {
        assert!(entry["uri"].as_str().is_some_and(|uri| !uri.is_empty()));
        assert!(entry["name"].as_str().is_some_and(|name| !name.is_empty()));
        assert!(
            entry["mimeType"]
                .as_str()
                .is_some_and(|mime| !mime.is_empty())
        );
    }
}

#[test]
fn types_follow_the_extension() {
    assert_eq!(mime_for(Path::new("a.json")), "application/json");
    assert_eq!(mime_for(Path::new("a.sarif")), "application/json");
    assert_eq!(mime_for(Path::new("a.md")), "text/markdown");
    assert_eq!(mime_for(Path::new("a.html")), "text/html");
    assert_eq!(mime_for(Path::new("a.txt")), "text/plain");
    assert_eq!(mime_for(Path::new("a.mmd")), "text/plain");
}

// --- Reading a bundle that is only an archive -------------------------------------
//
// The case the first version of this module missed: an ordinary export deletes its
// staging folder as soon as the archive is written, so by the time the tool
// registers anything there is nothing on disk to register. Found by running the
// server for real, not by a test.

/// Builds a zip shaped like a produced bundle.
fn bundle_archive(dir: &Path) -> std::path::PathBuf {
    use std::io::Write as _;

    let path = dir.join("demo_export.zip");
    let file = std::fs::File::create(&path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options: zip::write::FileOptions<'_, '_, ()> = zip::write::FileOptions::default();

    for (name, body) in [
        ("manifest.json", "{\"archives\":{}}"),
        (
            "reports/insights/06_security_scan.json",
            "{\"findings\":[]}",
        ),
        ("reports/insights/01_summary.txt", "summary\n"),
        // The copied project: the user's own files, deliberately not offered.
        ("project/src/notes.md", "private\n"),
        // Not a text artifact.
        ("reports/insights/diagram.png", "\0"),
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    path
}

#[test]
fn an_archive_is_registered_when_the_staging_folder_is_gone() {
    let _lock = guard();
    let dir = tempfile::tempdir().unwrap();
    let archive = bundle_archive(dir.path());
    // The staging folder the run used, already deleted — the default case.
    let staging = dir.path().join("staging-that-was-cleaned-up");

    register_bundle(&staging, Some(&archive));

    let listed = uris();
    assert!(
        listed.contains(&"homedeck://bundle/manifest.json".to_string()),
        "{listed:?}"
    );
    assert!(
        listed.contains(&"homedeck://bundle/reports/insights/06_security_scan.json".to_string())
    );
    assert!(!listed.iter().any(|uri| uri.contains("/project/")));
    assert!(!listed.iter().any(|uri| uri.ends_with(".png")));
}

#[test]
fn an_archived_resource_reads_back_without_unpacking() {
    let _lock = guard();
    let dir = tempfile::tempdir().unwrap();
    let archive = bundle_archive(dir.path());
    register_bundle(&dir.path().join("gone"), Some(&archive));

    let read_back = read("homedeck://bundle/reports/insights/01_summary.txt").unwrap();
    assert_eq!(read_back["contents"][0]["text"], "summary\n");
    assert_eq!(read_back["contents"][0]["mimeType"], "text/plain");

    // Nothing was extracted to do it.
    assert!(!dir.path().join("reports").exists());
}

/// A kept staging folder is still preferred: it is the same bundle, and reading a
/// file is cheaper than opening an archive for every request.
#[test]
fn a_staging_folder_wins_over_the_archive_when_it_is_still_there() {
    let _lock = guard();
    let staging = bundle();
    let dir = tempfile::tempdir().unwrap();
    let archive = bundle_archive(dir.path());

    register_bundle(staging.path(), Some(&archive));

    // `INDEX.md` exists only in the staging fixture, so its presence identifies the
    // source that was used.
    assert!(read("homedeck://bundle/INDEX.md").is_ok());
}

#[test]
fn a_7z_bundle_s_reports_are_listed_and_read_too() {
    let _lock = guard();
    let dir = tempfile::tempdir().unwrap();
    let source = bundle();
    let members: Vec<PathBuf> = [
        "manifest.json",
        "reports/insights/01_summary.txt",
        "project/src/notes.md",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    let archive = dir.path().join("demo_export.7z");
    homedeck_archive::pack_files(
        source.path(),
        &members,
        &archive,
        homedeck_archive::ArchiveFormat::SevenZip,
        &CancellationToken::new(),
    )
    .unwrap();

    register_bundle(&dir.path().join("gone"), Some(&archive));

    let listed = uris();
    assert_eq!(
        listed,
        [
            "homedeck://bundle/manifest.json",
            "homedeck://bundle/reports/insights/01_summary.txt"
        ]
    );
    let read_back = read("homedeck://bundle/reports/insights/01_summary.txt").unwrap();
    assert_eq!(read_back["contents"][0]["text"], "summary\n");
}

#[test]
fn an_archive_that_cannot_be_opened_registers_nothing() {
    let _lock = guard();
    let dir = tempfile::tempdir().unwrap();
    let broken = dir.path().join("not-a-zip.zip");
    std::fs::write(&broken, b"this is not a zip").unwrap();

    register_bundle(&dir.path().join("gone"), Some(&broken));
    assert!(
        list().is_empty(),
        "an unreadable archive must not produce URIs"
    );
}

#[test]
fn an_export_that_produced_no_archive_registers_nothing() {
    let _lock = guard();
    let dir = tempfile::tempdir().unwrap();
    register_bundle(&dir.path().join("gone"), None);
    assert!(list().is_empty());
}

#[test]
fn only_root_and_report_artifacts_are_offered() {
    assert!(is_bundle_artifact("manifest.json"));
    assert!(is_bundle_artifact("INDEX.md"));
    assert!(is_bundle_artifact("reports/insights/01_summary.txt"));
    assert!(!is_bundle_artifact("project/src/main.rs"));
    assert!(!is_bundle_artifact("reports/insights/diagram.png"));
    assert!(!is_bundle_artifact("bundle.zip"));
}
