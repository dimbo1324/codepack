//! `cargo xtask golden` — regenerates the golden reference artifacts by running the
//! archived legacy implementation against `tests/golden/fixtures`.
//!
//! This is the one command in the workspace that needs Python, and the one that
//! executes the legacy archive. It is deliberately **not** part of `gate`: CI never runs
//! legacy, it only compares against the references this command commits. See
//! `tests/golden/generate_reference.py` for the comparison specification.
//!
//! The archive is no longer in the working tree (owner decision 2026-11-29); it lives
//! in git history as `docs/__arch__/codepack-main.zip`. This command recovers it with
//! the `git` CLI (`git log --diff-filter=D` finds the commit that removed it, and
//! `git show <that>^:<path>` yields the bytes) rather than `git2`: `xtask` is
//! intentionally dependency-free (see its `Cargo.toml`), and a developer who
//! regenerates references already has `git` and Python. The archive is unpacked with
//! Python's own `zipfile` for the same reason. Neither the tests nor CI reach this code.

use std::path::Path;
use std::process::Command;

const LEGACY_ARCHIVE_PATH: &str = "docs/__arch__/codepack-main.zip";
const LEGACY_SRC_SUFFIX: &str = "codepack-main/src";
const FIXTURES_DIR: &str = "tests/golden/fixtures";
const REFERENCE_DIR: &str = "tests/golden/reference";
const GENERATOR: &str = "tests/golden/generate_reference.py";

fn python(root: &Path) -> Result<String, String> {
    for candidate in ["python", "python3", "py"] {
        let ok = Command::new(candidate)
            .arg("--version")
            .current_dir(root)
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);
        if ok {
            return Ok(candidate.to_string());
        }
    }
    Err(
        "no Python interpreter found on PATH (tried python, python3, py); \
         golden regeneration needs one, the test suite does not"
            .to_string(),
    )
}

fn recovery_hint() -> String {
    format!(
        "recover it by hand: git show \"$(git log -1 --diff-filter=D --format=%H -- \
         {LEGACY_ARCHIVE_PATH})^:{LEGACY_ARCHIVE_PATH}\" > legacy.zip"
    )
}

fn git_output(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| format!("could not run git: {error}; {}", recovery_hint()))?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed: {}; {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim(),
            recovery_hint()
        ));
    }
    Ok(output.stdout)
}

fn recover_archive(root: &Path, destination: &Path) -> Result<(), String> {
    println!("=== recovering the legacy archive from git history ===");
    let removed = git_output(
        root,
        &[
            "log",
            "-1",
            "--diff-filter=D",
            "--format=%H",
            "--",
            LEGACY_ARCHIVE_PATH,
        ],
    )?;
    let removed = String::from_utf8_lossy(&removed).trim().to_string();
    if removed.is_empty() {
        return Err(format!(
            "no commit in this clone's history removed {LEGACY_ARCHIVE_PATH} (a shallow \
             clone?); fetch the full history and retry; {}",
            recovery_hint()
        ));
    }
    let bytes = git_output(
        root,
        &["show", &format!("{removed}^:{LEGACY_ARCHIVE_PATH}")],
    )?;
    std::fs::write(destination, bytes)
        .map_err(|error| format!("could not write {}: {error}", destination.display()))
}

pub(crate) fn run(root: &Path) -> Result<(), String> {
    let interpreter = python(root)?;

    let work = root.join("target/golden-legacy");
    if work.exists() {
        std::fs::remove_dir_all(&work)
            .map_err(|error| format!("could not clear {}: {error}", work.display()))?;
    }
    std::fs::create_dir_all(&work)
        .map_err(|error| format!("could not create {}: {error}", work.display()))?;
    let archive = work.join("legacy.zip");
    recover_archive(root, &archive)?;

    let unpacked = work.join("tree");
    println!("=== unpacking legacy archive ===");
    let unpack = "import zipfile,sys; zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])";
    let status = Command::new(&interpreter)
        .arg("-c")
        .arg(unpack)
        .arg(&archive)
        .arg(&unpacked)
        .current_dir(root)
        .status()
        .map_err(|error| format!("failed to launch {interpreter}: {error}"))?;
    if !status.success() {
        return Err("unpacking the legacy archive failed".to_string());
    }

    let legacy_src = unpacked.join(LEGACY_SRC_SUFFIX);
    if !legacy_src.is_dir() {
        return Err(format!(
            "legacy sources not found at {} inside the archive",
            LEGACY_SRC_SUFFIX
        ));
    }

    println!("\n=== running legacy against the golden fixtures ===");
    let status = Command::new(&interpreter)
        .arg(root.join(GENERATOR))
        .arg(&legacy_src)
        .arg(root.join(FIXTURES_DIR))
        .arg(root.join(REFERENCE_DIR))
        .current_dir(root)
        .status()
        .map_err(|error| format!("failed to launch {interpreter}: {error}"))?;
    if !status.success() {
        return Err("legacy reference generation failed".to_string());
    }

    let _ = std::fs::remove_dir_all(&work);
    println!("\nreferences written to {REFERENCE_DIR}");
    println!("review the diff before committing: these files are the parity contract");
    Ok(())
}
