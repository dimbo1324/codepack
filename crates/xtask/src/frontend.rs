//! The pnpm half of the toolchain: Prettier formatting, and the frontend gate checks.
//!
//! Everything here is **optional on a developer machine and mandatory in CI**. A fresh
//! clone that has never run `pnpm install` must still be able to run `cargo xtask gate`
//! and get a meaningful answer about the Rust side, because most work in this repository
//! never touches the frontend — so a missing `node_modules` prints a notice and skips.
//!
//! In CI the same skip would be a silent hole: the checks would exist, report "skipped",
//! and exit 0, leaving unformatted or type-broken frontend code to pass. So when `CI` is
//! set, a missing toolchain is a failure instead — see [`require_or_skip`]. That is not
//! belt-and-braces with the workflow's `pnpm install` step, it is what makes deleting that
//! step impossible to do quietly.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::sha256_hex;

/// pnpm ships as `pnpm.CMD` on Windows, and `std::process::Command` only ever appends
/// `.exe` when resolving a bare name — so naming it `pnpm` fails with "program not found"
/// on the one platform this project currently targets.
pub(crate) const PNPM: &str = if cfg!(windows) { "pnpm.cmd" } else { "pnpm" };

/// Prettier lives in the workspace root's `node_modules`; `tsc`, ESLint and Vitest live
/// in the UI package's. One `pnpm install` produces both, so both are checked — a partial
/// install should skip loudly rather than fail halfway through the gate.
pub(crate) fn dependencies_installed(root: &Path) -> bool {
    root.join("node_modules").is_dir() && root.join("apps/desktop/ui/node_modules").is_dir()
}

pub(crate) fn skip_notice() {
    println!(
        "  skipped: apps/desktop/ui/node_modules is missing.\n  \
         Run `pnpm install` to include the frontend in this command."
    );
}

/// Decides whether the frontend steps run, skip, or fail.
///
/// Returns `Ok(true)` to run them, `Ok(false)` to skip on a developer machine, and `Err`
/// in CI — where an absent toolchain means the workflow lost its `pnpm install` step and
/// the checks would otherwise pass by not happening.
pub(crate) fn require_or_skip(root: &Path) -> Result<bool, String> {
    if dependencies_installed(root) {
        return Ok(true);
    }
    if std::env::var_os("CI").is_some() {
        return Err(
            "frontend dependencies are missing, and CI is set: the workflow must run \
             `pnpm install` before the gate, or these checks would silently skip"
                .to_string(),
        );
    }
    skip_notice();
    Ok(false)
}

fn pnpm(root: &Path, label: &str, args: &[&str]) -> Result<(), String> {
    println!("$ {PNPM} {}", args.join(" "));
    let status = Command::new(PNPM)
        .args(args)
        .current_dir(root)
        .status()
        .map_err(|error| format!("{label}: failed to launch `{PNPM}`: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(label.to_string())
    }
}

/// Rewrites frontend and configuration files in place. Paired with `cargo fmt --all` by
/// `cargo xtask fmt`, so one command covers both toolchains.
pub(crate) fn format_write(root: &Path) -> Result<(), String> {
    pnpm(root, "prettier", &["run", "format:write"])
}

/// The frontend's share of the gate, in cheapest-first order so an obvious formatting
/// slip does not wait behind a full type-check, and the slowest step — the Vitest suite —
/// runs last.
pub(crate) fn gate_checks(root: &Path) -> Result<(), String> {
    for (label, args) in GATE_STEPS {
        pnpm(root, label, args)?;
    }
    Ok(())
}

/// Each frontend gate step: the label reported on failure, and the pnpm arguments.
const GATE_STEPS: &[(&str, &[&str])] = &[
    ("prettier --check", &["run", "format"]),
    ("tsc", &["--filter", "@homedeck/ui", "typecheck"]),
    ("eslint", &["--filter", "@homedeck/ui", "lint"]),
    ("vitest", &["--filter", "@homedeck/ui", "test"]),
];

/// Names a Tauri config merged over `tauri.conf.json` for one build. Signing settings
/// point at a certificate that exists on one machine, so they stay outside the repository.
const TAURI_CONFIG_VARIABLE: &str = "HOMEDECK_TAURI_CONFIG";

/// The pnpm arguments of the bundle build.
///
/// A set but unusable override is an error: carrying on without it would produce an
/// unsigned installer from a run that asked for a signed one. Absolute, because the
/// build runs from `apps/desktop` rather than the caller's directory.
fn tauri_build_args(config_override: Option<&OsStr>) -> Result<Vec<String>, String> {
    let mut args = ["exec", "tauri", "build"].map(String::from).to_vec();
    let Some(value) = config_override else {
        return Ok(args);
    };
    let path = Path::new(value);
    match path.to_str() {
        Some(text) if path.is_absolute() && path.is_file() => {
            args.extend(["--config".to_string(), text.to_string()]);
            Ok(args)
        }
        _ => Err(format!(
            "{TAURI_CONFIG_VARIABLE} must be the absolute path of an existing file, got `{}`",
            path.display()
        )),
    }
}

/// Builds the host platform's installers: frontend bundle, release binary, then whichever
/// of `tauri.conf.json`'s bundle targets the host supports.
///
/// Runs from `apps/desktop`, and that detail is the whole trick. The Tauri CLI locates a
/// project by looking for `tauri.conf.json` in a *subfolder* of the working directory, and
/// this repository keeps the shell in `apps/desktop/src-tauri` beside the frontend in
/// `apps/desktop/ui`. Invoked from `ui`, the config is a sibling rather than a child and
/// the CLI aborts with "couldn't recognize the current folder as a Tauri project" — which
/// is exactly what the previously documented `--filter @homedeck/ui exec tauri dev`
/// command did. `apps/desktop` is the directory that contains both halves.
///
/// The CLI is a pnpm dev dependency rather than a global install, so the version that
/// builds a release is pinned by `pnpm-lock.yaml` like everything else. `tauri build` runs
/// `beforeBuildCommand` itself, so the frontend is not built twice.
pub(crate) fn package(root: &Path) -> Result<(), String> {
    if !dependencies_installed(root) {
        return Err("packaging needs the frontend toolchain: run `pnpm install` first".to_string());
    }
    let build_args = tauri_build_args(std::env::var_os(TAURI_CONFIG_VARIABLE).as_deref())?;
    let build_args: Vec<&str> = build_args.iter().map(String::as_str).collect();
    // Linux only, and before `tauri build`: `deb.files`/`rpm.files` need the CLI binary
    // and its completions/man page already on disk, not produced by the bundler itself
    // (audit 2026-09-07, L-1/L-10).
    crate::packaging_assets::prepare(root)?;
    pnpm(&root.join("apps/desktop"), "tauri build", &build_args)?;

    let bundle_root = root.join("target/release/bundle");
    report_bundles(&bundle_root)?;
    // After `report_bundles`, which is where the artifacts this copies from are confirmed
    // to exist.
    crate::installer::publish(root, &bundle_root)
}

/// Lists what the bundler actually produced, and checksums each format's directory.
///
/// One directory per bundle format, named by the bundler: `nsis` on Windows; `deb`, `rpm`
/// and `appimage` on Linux; `macos` and `dmg` on macOS. Naming `nsis` directly — which
/// this did until 2026-09-06 — meant that on Linux the build would succeed and the command
/// would then fail with "target/release/bundle/nsis is unreadable", reporting a missing
/// installer for a build that had just produced three.
///
/// `SHA256SUMS.txt` stays *inside* each format's directory rather than as one file above
/// them, because it holds bare names: `sha256sum -c` is run from the directory the file
/// sits in, and keeping that property is worth more than having a single file.
fn report_bundles(bundle_root: &Path) -> Result<(), String> {
    let mut formats: Vec<PathBuf> = std::fs::read_dir(bundle_root)
        .map_err(|error| {
            format!(
                "tauri build succeeded but {} is unreadable: {error}",
                bundle_root.display()
            )
        })?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    formats.sort();

    let mut produced = 0usize;
    for format in &formats {
        let artifacts = artifacts_in(format)?;
        if artifacts.is_empty() {
            continue;
        }

        println!("\n{}:", format.display());
        for artifact in &artifacts {
            let size = artifact.metadata().map(|meta| meta.len()).unwrap_or(0);
            println!(
                "  {} ({:.1} MiB)",
                artifact.file_name().unwrap_or_default().to_string_lossy(),
                size as f64 / (1024.0 * 1024.0)
            );
            produced += 1;
        }
        let sums = write_checksums(format)?;
        println!("  checksums: {}", sums.display());
    }

    // A build that reports success and leaves nothing behind is the case worth naming:
    // it means the bundler wrote somewhere this does not know about, and silence here
    // would read as "packaged fine".
    if produced == 0 {
        return Err(format!(
            "tauri build succeeded but produced no artifact under {}",
            bundle_root.display()
        ));
    }
    Ok(())
}

const CHECKSUM_FILE: &str = "SHA256SUMS.txt";

/// Format directories where the bundler leaves working files beside what is published,
/// with the one extension that is. Beside a `.dmg` Tauri leaves its build script and the
/// volume icon; checksumming those would make verification fail for anyone who downloaded
/// only the published files.
const PUBLISHED_EXTENSIONS: &[(&str, &str)] = &[("dmg", "dmg")];

/// The publishable files directly inside one format directory, sorted.
fn artifacts_in(format: &Path) -> Result<Vec<PathBuf>, String> {
    let published = PUBLISHED_EXTENSIONS
        .iter()
        .find(|(directory, _)| format.file_name() == Some(directory.as_ref()))
        .map(|(_, extension)| *extension);
    let mut files: Vec<PathBuf> = std::fs::read_dir(format)
        .map_err(|error| format!("cannot list {}: {error}", format.display()))?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.file_name() != Some(CHECKSUM_FILE.as_ref()))
        .filter(|path| published.is_none_or(|wanted| path.extension() == Some(wanted.as_ref())))
        .collect();
    files.sort();
    Ok(files)
}

/// Writes `SHA256SUMS.txt` beside the installers, in the format `sha256sum -c` reads:
/// the hex digest, two spaces, the file name.
///
/// This is the half of stage S14's "signed, checksummed release" that needs nothing but
/// arithmetic. It does not replace code signing: a checksum proves a download arrived
/// intact, not that it came from anyone in particular, and only a certificate can say
/// the second thing.
///
/// Names, never paths — the file is published next to the installers and verified from
/// the directory it sits in. Entries are sorted, so the same set of files always
/// produces the same file.
fn write_checksums(bundle: &Path) -> Result<PathBuf, String> {
    let mut lines: Vec<String> = Vec::new();
    for path in artifacts_in(bundle)? {
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let hex = sha256_hex(&bytes);
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        lines.push(format!("{hex}  {name}"));
    }

    let target = bundle.join(CHECKSUM_FILE);
    let mut body = lines.join("\n");
    body.push('\n');
    std::fs::write(&target, body)
        .map_err(|error| format!("cannot write {}: {error}", target.display()))?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The SHA-256 of the empty input, from the standard's own test vectors. It pins the
    /// digest this file publishes, rather than only pinning it against itself.
    const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    /// The gate must run the UI's own test suite, not only its static checks — a frontend
    /// whose tests exist but never run in the gate is the "runs nowhere" hole again.
    #[test]
    fn the_frontend_gate_runs_format_types_lint_and_tests() {
        let scripts: Vec<&str> = GATE_STEPS
            .iter()
            .map(|(_, args)| *args.last().expect("every step names a script"))
            .collect();
        assert_eq!(scripts, ["format", "typecheck", "lint", "test"]);
        for (_, args) in &GATE_STEPS[1..] {
            assert_eq!(&args[..2], ["--filter", "@homedeck/ui"]);
        }
    }

    /// Every script the gate calls must exist in the UI package, or the gate fails for a
    /// reason that has nothing to do with the code under test.
    #[test]
    fn every_gate_script_exists_in_the_ui_package() {
        let manifest = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/desktop/ui/package.json"),
        )
        .expect("the UI package manifest");
        for script in ["typecheck", "lint", "test"] {
            assert!(
                manifest.contains(&format!("\"{script}\": \"")),
                "apps/desktop/ui/package.json has no `{script}` script"
            );
        }
        assert!(
            !manifest.contains("svelte"),
            "the UI package still mentions Svelte"
        );
    }

    #[test]
    fn a_build_without_an_override_uses_the_repository_config_alone() {
        assert_eq!(tauri_build_args(None).unwrap(), ["exec", "tauri", "build"]);
    }

    #[test]
    fn an_override_config_is_passed_to_the_bundler() {
        let directory = tempfile::tempdir().unwrap();
        let config = directory.path().join("signing.conf.json");
        std::fs::write(&config, "{}").unwrap();

        let args = tauri_build_args(Some(config.as_os_str())).unwrap();
        assert_eq!(args[3..], ["--config", config.to_str().unwrap()]);
    }

    /// Falling back to an unsigned build is the one outcome a set variable must not have.
    #[test]
    fn an_unusable_override_stops_the_build() {
        let directory = tempfile::tempdir().unwrap();
        let missing = directory.path().join("absent.json");
        for value in [
            missing.as_os_str(),
            directory.path().as_os_str(),
            OsStr::new("Cargo.toml"),
            OsStr::new(""),
        ] {
            let error = tauri_build_args(Some(value)).unwrap_err();
            assert!(error.contains(TAURI_CONFIG_VARIABLE), "{error}");
        }
    }

    #[test]
    fn checksums_are_written_in_the_format_sha256sum_reads() {
        let bundle = tempfile::tempdir().unwrap();
        std::fs::write(bundle.path().join("homedeck_setup.exe"), b"").unwrap();

        let written = write_checksums(bundle.path()).unwrap();
        assert_eq!(written, bundle.path().join(CHECKSUM_FILE));

        let body = std::fs::read_to_string(&written).unwrap();
        assert_eq!(body, format!("{EMPTY_SHA256}  homedeck_setup.exe\n"));
    }

    /// Names, never paths: the file is published beside the installers and verified from
    /// the directory it sits in.
    #[test]
    fn entries_carry_the_file_name_alone() {
        let bundle = tempfile::tempdir().unwrap();
        std::fs::write(bundle.path().join("installer.exe"), b"payload").unwrap();

        let body = std::fs::read_to_string(write_checksums(bundle.path()).unwrap()).unwrap();
        assert!(body.ends_with("  installer.exe\n"), "{body}");
        assert!(!body.contains(std::path::MAIN_SEPARATOR), "{body}");
    }

    /// Sorted, so the same set of files always produces the same file.
    #[test]
    fn entries_are_sorted_and_the_output_is_stable() {
        let bundle = tempfile::tempdir().unwrap();
        for name in ["c.exe", "a.exe", "b.exe"] {
            std::fs::write(bundle.path().join(name), name.as_bytes()).unwrap();
        }

        let first = std::fs::read_to_string(write_checksums(bundle.path()).unwrap()).unwrap();
        let names: Vec<&str> = first
            .lines()
            .map(|line| line.split_whitespace().nth(1).unwrap())
            .collect();
        assert_eq!(names, ["a.exe", "b.exe", "c.exe"]);

        // Re-running over the same directory reproduces it exactly, including the fact
        // that the previous SHA256SUMS.txt is not hashed into the new one.
        let second = std::fs::read_to_string(write_checksums(bundle.path()).unwrap()).unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn the_checksum_file_never_hashes_itself() {
        let bundle = tempfile::tempdir().unwrap();
        std::fs::write(bundle.path().join("installer.exe"), b"x").unwrap();
        std::fs::write(bundle.path().join(CHECKSUM_FILE), "stale\n").unwrap();

        let body = std::fs::read_to_string(write_checksums(bundle.path()).unwrap()).unwrap();
        assert_eq!(body.lines().count(), 1);
        assert!(!body.contains(CHECKSUM_FILE));
    }

    #[test]
    fn a_directory_is_not_an_artifact() {
        let bundle = tempfile::tempdir().unwrap();
        std::fs::create_dir(bundle.path().join("nested")).unwrap();
        std::fs::write(bundle.path().join("installer.exe"), b"x").unwrap();

        let body = std::fs::read_to_string(write_checksums(bundle.path()).unwrap()).unwrap();
        assert_eq!(body.lines().count(), 1);
        assert!(body.ends_with("  installer.exe\n"));
    }

    #[test]
    fn an_empty_bundle_still_writes_a_file_rather_than_nothing() {
        let bundle = tempfile::tempdir().unwrap();
        let body = std::fs::read_to_string(write_checksums(bundle.path()).unwrap()).unwrap();
        assert_eq!(body, "\n");
    }

    #[test]
    fn a_directory_that_is_not_there_is_an_error_that_names_it() {
        let bundle = tempfile::tempdir().unwrap();
        let missing = bundle.path().join("absent");
        let error = write_checksums(&missing).unwrap_err();
        assert!(error.contains("absent"), "{error}");
    }

    /// The Linux case this function exists for: three formats in one build, each with
    /// its own directory, each checksummed where it sits.
    #[test]
    fn every_bundle_format_is_reported_and_checksummed() {
        let root = tempfile::tempdir().unwrap();
        for (format, artifact) in [
            ("deb", "homedeck_2.0.0_amd64.deb"),
            ("rpm", "homedeck-2.0.0-1.x86_64.rpm"),
            ("appimage", "homedeck_2.0.0_amd64.AppImage"),
        ] {
            let dir = root.path().join(format);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(artifact), format.as_bytes()).unwrap();
        }

        report_bundles(root.path()).expect("three formats is a successful package run");

        for (format, artifact) in [
            ("deb", "homedeck_2.0.0_amd64.deb"),
            ("rpm", "homedeck-2.0.0-1.x86_64.rpm"),
            ("appimage", "homedeck_2.0.0_amd64.AppImage"),
        ] {
            let sums = root.path().join(format).join(CHECKSUM_FILE);
            let body = std::fs::read_to_string(&sums).unwrap();
            assert!(body.trim_end().ends_with(artifact), "{format}: {body:?}");
        }
    }

    /// The shape a macOS build leaves behind: the `.app` is a directory, and the `dmg`
    /// directory holds the bundler's own script and icon beside the disk image.
    #[test]
    fn a_macos_build_checksums_the_disk_image_alone() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("macos/homedeck.app");
        std::fs::create_dir_all(&app).unwrap();
        let support = root.path().join("share/create-dmg");
        std::fs::create_dir_all(&support).unwrap();
        let dmg = root.path().join("dmg");
        std::fs::create_dir_all(&dmg).unwrap();
        for name in ["homedeck_2.0.0_aarch64.dmg", "bundle_dmg.sh", "icon.icns"] {
            std::fs::write(dmg.join(name), name.as_bytes()).unwrap();
        }

        report_bundles(root.path()).expect("a disk image is a successful package run");

        let body = std::fs::read_to_string(dmg.join(CHECKSUM_FILE)).unwrap();
        assert_eq!(body.lines().count(), 1, "{body}");
        assert!(body.ends_with("  homedeck_2.0.0_aarch64.dmg\n"), "{body}");
        assert!(!root.path().join("macos").join(CHECKSUM_FILE).exists());
    }

    #[test]
    fn working_files_without_a_disk_image_are_not_a_package() {
        let root = tempfile::tempdir().unwrap();
        let dmg = root.path().join("dmg");
        std::fs::create_dir_all(&dmg).unwrap();
        std::fs::write(dmg.join("bundle_dmg.sh"), b"#!/bin/sh\n").unwrap();

        let error = report_bundles(root.path()).unwrap_err();
        assert!(error.contains("no artifact"), "{error}");
    }

    /// A bundler that reports success and writes nothing is the failure this must not
    /// paper over — it is what "target/release/bundle/nsis is unreadable" used to be on
    /// Linux, said badly.
    #[test]
    fn a_build_that_left_no_artifact_is_an_error_rather_than_a_quiet_success() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("deb")).unwrap();

        let error = report_bundles(root.path()).unwrap_err();
        assert!(error.contains("no artifact"), "{error}");
    }

    /// And a missing bundle root names itself, since that is the one case where the
    /// build genuinely wrote somewhere unexpected.
    #[test]
    fn a_missing_bundle_root_is_named_in_the_error() {
        let root = tempfile::tempdir().unwrap();
        let error = report_bundles(&root.path().join("bundle")).unwrap_err();
        assert!(error.contains("bundle"), "{error}");
    }
}
