use std::fs;
use std::path::{Path, PathBuf};

use homedeck_core::CancellationToken;
use homedeck_disk::{DiskError, DiskReport, DiskScanOptions, scan};

fn write(root: &Path, relative: &str, bytes: usize) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, vec![b'x'; bytes]).unwrap();
}

fn run(root: &Path) -> DiskReport {
    run_with(root, &DiskScanOptions::default())
}

fn run_with(root: &Path, options: &DiskScanOptions) -> DiskReport {
    scan(root, options, &|_| {}, &CancellationToken::new()).unwrap()
}

fn relative(report: &DiskReport, path: &str) -> String {
    PathBuf::from(path)
        .strip_prefix(&report.root)
        .unwrap()
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

type Row = (String, String, u64, u64);

fn reclaimable(report: &DiskReport) -> Vec<Row> {
    let mut found: Vec<Row> = report
        .reclaimable
        .iter()
        .map(|item| {
            (
                relative(report, &item.path),
                item.category.clone(),
                item.bytes,
                item.files,
            )
        })
        .collect();
    found.sort();
    found
}

fn row(path: &str, category: &str, bytes: u64, files: u64) -> Row {
    (path.to_string(), category.to_string(), bytes, files)
}

#[test]
fn totals_children_and_largest_files_add_up() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "top.bin", 700);
    write(dir.path(), "alpha/one.bin", 100);
    write(dir.path(), "alpha/deep/deeper/two.bin", 900);
    write(dir.path(), "beta/three.bin", 50);
    fs::create_dir_all(dir.path().join("empty")).unwrap();

    let report = run(dir.path());

    assert_eq!(report.total_bytes, 1750);
    assert_eq!(report.total_files, 4);
    assert_eq!(report.unreadable, 0);
    assert_eq!(report.skipped_links, 0);
    let children: Vec<_> = report
        .children
        .iter()
        .map(|child| {
            (
                relative(&report, &child.path),
                child.bytes,
                child.files,
                child.is_dir,
            )
        })
        .collect();
    assert_eq!(
        children,
        [
            ("alpha".to_string(), 1000, 2, true),
            ("top.bin".to_string(), 700, 1, false),
            ("beta".to_string(), 50, 1, true),
            ("empty".to_string(), 0, 0, true),
        ]
    );
    let files: Vec<_> = report
        .largest_files
        .iter()
        .map(|file| (relative(&report, &file.path), file.bytes))
        .collect();
    assert_eq!(
        files,
        [
            ("alpha/deep/deeper/two.bin".to_string(), 900),
            ("top.bin".to_string(), 700),
            ("alpha/one.bin".to_string(), 100),
            ("beta/three.bin".to_string(), 50),
        ]
    );
}

#[test]
fn limits_cut_the_lists_but_never_the_totals() {
    let dir = tempfile::tempdir().unwrap();
    for index in 1..=30usize {
        write(dir.path(), &format!("dir-{index:02}/file"), index);
        write(dir.path(), &format!("project-{index:02}/Cargo.toml"), 0);
        write(dir.path(), &format!("project-{index:02}/target/out"), index);
    }
    let options = DiskScanOptions {
        top_children: 3,
        top_files: 2,
        top_reclaimable: 4,
    };

    let report = run_with(dir.path(), &options);

    assert_eq!(report.children.len(), 3);
    assert_eq!(report.largest_files.len(), 2);
    assert_eq!(report.reclaimable.len(), 4);
    assert_eq!(report.total_bytes, 2 * (1..=30).sum::<u64>());
    assert_eq!(report.total_files, 90);
    let sizes: Vec<_> = report.reclaimable.iter().map(|item| item.bytes).collect();
    assert_eq!(sizes, [30, 29, 28, 27]);
    assert_eq!(report.largest_files[0].bytes, 30);
}

#[test]
fn zero_limits_produce_empty_lists_and_full_totals() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "a/b", 10);
    let options = DiskScanOptions {
        top_children: 0,
        top_files: 0,
        top_reclaimable: 0,
    };

    let report = run_with(dir.path(), &options);

    assert!(report.children.is_empty());
    assert!(report.largest_files.is_empty());
    assert!(report.reclaimable.is_empty());
    assert_eq!((report.total_bytes, report.total_files), (10, 1));
}

#[test]
fn every_category_is_found_beside_or_inside_its_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "web/package.json", 1);
    write(root, "web/node_modules/pkg/index.js", 10);
    write(root, "web/dist/app.js", 11);
    write(root, "rs/Cargo.toml", 1);
    write(root, "rs/target/debug/bin", 12);
    write(root, "py/pyproject.toml", 1);
    write(root, "py/build/lib/a.py", 13);
    write(root, "py/env/pyvenv.cfg", 14);
    write(root, "py/env/lib/site.py", 1);
    write(root, "py/src/__pycache__/m.pyc", 16);
    write(root, "jvm/build.gradle.kts", 1);
    write(root, "jvm/.gradle/8.5/cache.bin", 17);
    write(root, "net/App.csproj", 1);
    write(root, "net/bin/Debug/App.dll", 18);
    write(root, "net/obj/project.assets.json", 19);
    write(root, "jar/pom.xml", 1);
    write(root, "jar/target/classes/A.class", 20);

    let report = run(root);

    assert_eq!(
        reclaimable(&report),
        [
            row("jar/target", "maven_target", 20, 1),
            row("jvm/.gradle", "gradle_cache", 17, 1),
            row("net/bin", "dotnet_build", 18, 1),
            row("net/obj", "dotnet_build", 19, 1),
            row("py/build", "build_output", 13, 1),
            row("py/env", "python_venv", 15, 2),
            row("py/src/__pycache__", "python_cache", 16, 1),
            row("rs/target", "rust_target", 12, 1),
            row("web/dist", "build_output", 11, 1),
            row("web/node_modules", "node_modules", 10, 1),
        ]
    );
}

#[test]
fn lookalike_names_without_evidence_are_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    for path in [
        "photos/target/a",
        "photos/build/a",
        "photos/dist/a",
        "photos/node_modules/a",
        "photos/bin/a",
        "photos/obj/a",
        "photos/.gradle/a",
        "photos/__pycache__/a.txt",
        "photos/venv/a",
    ] {
        write(dir.path(), path, 5);
    }
    // A directory carrying the evidence's name proves nothing.
    write(dir.path(), "fake/Cargo.toml/inner", 1);
    write(dir.path(), "fake/pom.xml/inner", 1);
    write(dir.path(), "fake/target/a", 1);

    let report = run(dir.path());

    assert!(report.reclaimable.is_empty(), "{:?}", report.reclaimable);
}

#[test]
fn nested_reclaimable_directories_are_counted_once() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "app/package.json", 1);
    write(root, "app/node_modules/dep/package.json", 2);
    write(root, "app/node_modules/dep/node_modules/sub/index.js", 3);
    write(root, "app/node_modules/dep/dist/out.js", 4);
    write(root, "app/node_modules/dep/__pycache__/x.pyc", 5);
    write(root, "env/pyvenv.cfg", 6);
    write(root, "env/lib/__pycache__/y.pyc", 7);

    let report = run(root);

    assert_eq!(
        reclaimable(&report),
        [
            row("app/node_modules", "node_modules", 14, 4),
            row("env", "python_venv", 13, 2),
        ]
    );
}

#[test]
fn nothing_inside_an_unproven_node_modules_is_offered() {
    // A global installation: no manifest beside `node_modules`, one inside every package.
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "global/node_modules/tool/package.json", 1);
    write(
        dir.path(),
        "global/node_modules/tool/node_modules/a/i.js",
        1,
    );
    write(dir.path(), "global/node_modules/tool/dist/cli.js", 1);

    assert!(run(dir.path()).reclaimable.is_empty());
}

#[test]
fn the_root_itself_is_never_offered() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "pyvenv.cfg", 1);
    write(dir.path(), "lib/a.py", 1);

    assert!(run(dir.path()).reclaimable.is_empty());
}

#[test]
fn a_deep_tree_is_totalled_to_the_bottom() {
    let dir = tempfile::tempdir().unwrap();
    let mut path = dir.path().to_path_buf();
    for _ in 0..400 {
        path.push("d");
    }
    // Not every platform allows a path this long; stop at whatever depth it accepts.
    while fs::create_dir_all(&path).is_err() {
        assert!(path.pop());
    }
    fs::write(path.join("leaf"), b"abc").unwrap();

    let report = run(dir.path());

    assert_eq!(report.unreadable, 0);
    assert_eq!((report.total_bytes, report.total_files), (3, 1));
    assert_eq!(report.children.len(), 1);
    assert_eq!(report.children[0].bytes, 3);
}

#[test]
fn a_cancelled_token_yields_no_report() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "a", 1);
    let cancel = CancellationToken::new();
    cancel.cancel();

    let result = scan(dir.path(), &DiskScanOptions::default(), &|_| {}, &cancel);

    assert!(matches!(result, Err(DiskError::Cancelled)), "{result:?}");
}

#[test]
fn a_missing_root_and_a_file_root_are_errors() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "file", 1);
    let options = DiskScanOptions::default();
    let cancel = CancellationToken::new();

    let missing = scan(&dir.path().join("nope"), &options, &|_| {}, &cancel);
    let file = scan(&dir.path().join("file"), &options, &|_| {}, &cancel);

    assert!(
        matches!(missing, Err(DiskError::Root { .. })),
        "{missing:?}"
    );
    assert!(
        matches!(file, Err(DiskError::NotADirectory { .. })),
        "{file:?}"
    );
}

#[test]
fn repeated_scans_agree_and_leave_the_tree_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    for index in 0..60usize {
        write(dir.path(), &format!("p{index}/Cargo.toml"), 1);
        write(dir.path(), &format!("p{index}/target/out"), index % 7);
    }
    let options = DiskScanOptions {
        top_children: 5,
        top_files: 5,
        top_reclaimable: 5,
    };

    let first = run_with(dir.path(), &options);
    for _ in 0..5 {
        assert_eq!(run_with(dir.path(), &options), first);
    }
    assert_eq!(first.total_files, 120);
    assert!(dir.path().join("p0/target/out").is_file());
}

#[test]
fn the_report_serialises_with_the_agreed_field_names() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rs/Cargo.toml", 1);
    write(dir.path(), "rs/target/a", 2);

    let value = serde_json::to_value(run(dir.path())).unwrap();

    for key in [
        "root",
        "total_bytes",
        "total_files",
        "children",
        "largest_files",
        "reclaimable",
        "unreadable",
        "skipped_links",
    ] {
        assert!(value.get(key).is_some(), "{key}");
    }
    assert_eq!(value["children"][0]["is_dir"], true);
    assert_eq!(value["reclaimable"][0]["category"], "rust_target");
    assert_eq!(value["reclaimable"][0]["files"], 1);
}

/// A directory link that needs no privilege: a junction on Windows, a symlink elsewhere.
fn link_directory(target: &Path, link: &Path) {
    #[cfg(windows)]
    {
        let status = std::process::Command::new("cmd")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .stdout(std::process::Stdio::null())
            .status()
            .unwrap();
        assert!(status.success(), "mklink /J failed");
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[test]
fn directory_links_are_counted_and_never_followed() {
    let outside = tempfile::tempdir().unwrap();
    write(outside.path(), "huge", 10_000);
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "own", 1);
    fs::create_dir_all(dir.path().join("sub")).unwrap();
    link_directory(outside.path(), &dir.path().join("sub").join("escape"));
    link_directory(dir.path(), &dir.path().join("sub").join("cycle"));

    let report = run(dir.path());

    assert_eq!(report.total_bytes, 1);
    assert_eq!(report.total_files, 1);
    assert_eq!(report.skipped_links, 2);
    assert_eq!(report.largest_files.len(), 1);
}

#[test]
fn a_linked_manifest_or_target_proves_nothing() {
    let outside = tempfile::tempdir().unwrap();
    write(outside.path(), "built", 100);
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rs/Cargo.toml", 1);
    link_directory(outside.path(), &dir.path().join("rs").join("target"));

    let report = run(dir.path());

    assert!(report.reclaimable.is_empty());
    assert_eq!(report.skipped_links, 1);
    assert_eq!(report.total_bytes, 1);
}

#[test]
fn a_link_offered_as_the_root_is_refused() {
    let target = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("link");
    link_directory(target.path(), &link);

    let result = scan(
        &link,
        &DiskScanOptions::default(),
        &|_| {},
        &CancellationToken::new(),
    );

    assert!(
        matches!(result, Err(DiskError::RootIsLink { .. })),
        "{result:?}"
    );
}

#[cfg(unix)]
#[test]
fn file_symlinks_are_counted_and_never_followed() {
    let outside = tempfile::tempdir().unwrap();
    write(outside.path(), "huge", 10_000);
    let dir = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path().join("huge"), dir.path().join("alias")).unwrap();

    let report = run(dir.path());

    assert_eq!((report.total_bytes, report.total_files), (0, 0));
    assert_eq!(report.skipped_links, 1);
}

#[cfg(unix)]
#[test]
fn an_unreadable_directory_is_counted_instead_of_failing_the_scan() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "open/a", 2);
    write(dir.path(), "locked/b", 3);
    let locked = dir.path().join("locked");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    // A privileged user reads it anyway, and then there is nothing to count.
    let enforced = fs::read_dir(&locked).is_err();

    let report = run(dir.path());
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();

    let (unreadable, bytes) = if enforced { (1, 2) } else { (0, 5) };
    assert_eq!(report.unreadable, unreadable);
    assert_eq!(report.total_bytes, bytes);
}
