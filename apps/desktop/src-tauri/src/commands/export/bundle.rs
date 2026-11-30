//! Opening a finished export: which directory it is read from, and the cache of
//! unpacked bundles behind that.

use std::sync::{Mutex, PoisonError};

use crate::commands::ValidatedResultPath;
use crate::error::{CommandError, CommandResult, code};

/// Where an export's reports actually live, once the run has finished.
///
/// The bundle is written into a **staging directory that the pipeline then deletes** —
/// the surviving artifact is the archive. So neither `PROJECT_PROFILE.json` nor
/// `REPORT_DASHBOARD.html` exists as a loose file next to the result, and reading them
/// means extracting first. (A run with `keep_staging_folder` left staging in place, but
/// relying on that would make Analytics work only for users who enabled a debugging
/// setting.)
///
/// Extraction goes to a per-bundle directory beside the archive rather than a temporary
/// one, so the dashboard's relative links to the other reports keep resolving after this
/// call returns and the user can browse them. Extracting again over an existing
/// directory is harmless and keeps the copy current.
///
/// Takes `paths` explicitly rather than resolving one internally. See
/// [`ValidatedResultPath::resolve`] for why: it is what lets `commands::ai`'s tests prove
/// `prepare_handoff` actually accepts a run this installation produced, rather than only
/// proving (as every test on it did before audit 2026-09-07, S-1/S-2/T-1) that it rejects
/// one that was never recorded. The one production caller, `commands::ai::prepare_handoff`,
/// resolves the real `AppPaths` itself and passes it straight through.
pub(crate) fn extracted_bundle_dir_at(
    paths: &homedeck_core::AppPaths,
    result_path: &str,
) -> CommandResult<std::path::PathBuf> {
    let validated = ValidatedResultPath::resolve(paths, result_path)?;
    extract_validated_bundle(paths, &validated)
}

/// The extraction itself, once the path is known to be an export this installation
/// produced.
///
/// Separated from the check so the two can be read — and tested — apart: this function
/// decides *how* a bundle is opened, and its caller decides *whether* it may be. Audit
/// 2026-09-07, S-1: this used to take a bare `&Path`, and five of the six commands that
/// open a bundle called it directly on an unvalidated path from the webview — `[bundle,
/// result_path]` looked exactly like the checked call this doc comment already claimed
/// was the only one, and the compiler had no way to tell the two apart. Taking a
/// [`ValidatedResultPath`] instead means there is no longer a `&Path` lying around that
/// this function *could* be called with by mistake: the only way to have one is to have
/// already called [`super::resolve_export_result`]/[`ValidatedResultPath::resolve`].
pub(super) fn extract_validated_bundle(
    paths: &homedeck_core::AppPaths,
    validated: &ValidatedResultPath,
) -> CommandResult<std::path::PathBuf> {
    // Bundle commands run off the main thread, so two of them can ask for one bundle at
    // once, and extraction rewrites its directory in place.
    static EXTRACTION: Mutex<()> = Mutex::new(());
    let _extracting = EXTRACTION.lock().unwrap_or_else(PoisonError::into_inner);

    let path = validated.as_path();
    // A split export hands back the archive-set *directory*; a single-ZIP export hands
    // back the file.
    if path.is_dir() {
        if path.join("ARCHIVE_SET_MANIFEST.json").is_file() {
            let destination = extraction_dir_for(paths, path)?;
            homedeck_archive::restore_archive_set(path, &destination).map_err(CommandError::new)?;
            return Ok(destination);
        }
        // Already-extracted content, or a kept staging directory.
        return Ok(path.to_path_buf());
    }

    if !path.is_file() {
        // Validation canonicalized this path a moment ago; getting here means the file
        // vanished in the window since, not that the path was ever wrong.
        return Err(CommandError::coded(
            code::RESULT_MISSING,
            format!(
                "the export result is no longer where it was recorded: {}",
                homedeck_core::display_path(path)
            ),
        ));
    }

    // Before the destination directory is created, so a `.rar` opened on a machine
    // with no RAR tool says how to get one and leaves nothing behind.
    homedeck_archive::ArchiveFormat::ensure_readable(path).map_err(CommandError::new)?;

    let destination = extraction_dir_for(paths, path)?;
    // Validates every member against path traversal before writing it and bounds what
    // the archive may expand into, whichever container it is.
    homedeck_archive::extract_bundle(path, &destination, &homedeck_core::CancellationToken::new())
        .map_err(CommandError::new)?;
    Ok(destination)
}

/// Where a bundle is unpacked for reading.
///
/// The `extracted/` cache's location: the application's own data directory, not the
/// settings directory (audit 2026-09-07, S-9). `settings_dir()` — `~/.config` on Linux —
/// is exactly what the database moved *out of* five commits earlier (`layout()`'s own
/// doc comment: a multi-megabyte file there "lands in the directory people put in a
/// dotfiles repository or sync between machines"). A distributed bundle is worse: a full
/// copy of somebody's source tree, hundreds of megabytes, growing every time a new
/// archive is opened, with nothing that ever cleaned it up.
pub(super) fn extraction_cache_root(paths: &homedeck_core::AppPaths) -> std::path::PathBuf {
    paths.data_dir().join("extracted")
}

/// Under the application's own data directory rather than beside the archive. Writing a
/// `_extracted` folder next to somebody's file is a liberty a command should not take —
/// the user never opens that folder by hand, and the archive may sit anywhere. The name
/// is a hash of the archive's path, so two bundles never collide and re-opening the same
/// one reuses its directory.
pub(super) fn extraction_dir_for(
    paths: &homedeck_core::AppPaths,
    archive: &std::path::Path,
) -> CommandResult<std::path::PathBuf> {
    use sha2::{Digest, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(archive.to_string_lossy().as_bytes());
    let digest = hasher.finalize();
    let mut key = String::with_capacity(16);
    for byte in digest.iter().take(8) {
        use std::fmt::Write as _;
        let _ = write!(key, "{byte:02x}");
    }

    let destination = extraction_cache_root(paths).join(key);
    std::fs::create_dir_all(&destination).map_err(|source| {
        let code = crate::error::io_code(&source);
        CommandError {
            code,
            ..CommandError::new(format!(
                "cannot prepare {}: {source}",
                homedeck_core::display_path(&destination)
            ))
        }
    })?;
    Ok(destination)
}

/// Retention for the `extracted/` cache (audit 2026-09-07, S-9): every entry is
/// reproducible by re-extracting the archive it came from, so this is a cache, not user
/// data, and gets the same shape the scan cache already has — a ceiling and a sweep —
/// rather than growing forever. Hardcoded rather than a `Config` field, matching the
/// scan cache's own `MAX_ENTRIES`: a user has no reason to tune how long a *cache*
/// keeps entries around, only whether the feature that fills it works.
pub(super) const EXTRACTION_CACHE_RETENTION_DAYS: u32 = 14;
pub(super) const EXTRACTION_CACHE_TOTAL_CAP_MB: u64 = 1024;
pub(super) const BYTES_PER_MEBIBYTE: u64 = 1024 * 1024;

/// Runs once at application startup: discards the pre-S-9 cache location if it still
/// exists (its content is reproducible, so deleting is safe and simpler than migrating
/// a cache), then sweeps the current one. Best-effort throughout — a cache that fails
/// to clean itself up must not stop the application from starting.
pub(crate) fn migrate_and_sweep_extraction_cache(paths: &homedeck_core::AppPaths) {
    let legacy = paths.settings_dir().join("extracted");
    if legacy.is_dir() {
        let _ = std::fs::remove_dir_all(&legacy);
    }
    let _ = sweep_extraction_cache(&extraction_cache_root(paths));
}

/// One directory's total on-disk size and the newest modification time among the files
/// inside it — "newest", because [`extract_validated_bundle`] rewrites every file in an
/// entry each time its bundle is reopened, so the freshest file inside is a truer signal
/// of "last used" than the entry directory's own inode, which need not change when only
/// existing files are rewritten in place.
fn dir_stats(dir: &std::path::Path) -> (u64, std::time::SystemTime) {
    let mut total_bytes = 0u64;
    let mut newest = std::time::SystemTime::UNIX_EPOCH;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(read_dir) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in read_dir.flatten() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if metadata.is_dir() {
                stack.push(entry.path());
                continue;
            }
            total_bytes += metadata.len();
            if let Ok(modified) = metadata.modified()
                && modified > newest
            {
                newest = modified;
            }
        }
    }
    (total_bytes, newest)
}

/// Deletes an entry past [`EXTRACTION_CACHE_RETENTION_DAYS`], then deletes the
/// least-recently-used remaining entries until the cache is under
/// [`EXTRACTION_CACHE_TOTAL_CAP_MB`] — the same two-stage shape `homedeck_engine`'s
/// `LogSink::sweep` uses for the activity log. Kept as its own, separately simple
/// function rather than sharing that one: a log sweep removes name-filtered *files* by
/// their own mtime, this removes arbitrary *directories* by the newest mtime among the
/// files recursively inside them, and forcing one abstraction over both would need more
/// parameters and indirection than either version has on its own (the same
/// duplication-over-coupling trade `homedeck_engine::text_dump`'s own module doc already
/// makes for a similarly small, differently-shaped pair of helpers).
pub(super) fn sweep_extraction_cache(cache_root: &std::path::Path) -> std::io::Result<()> {
    let Ok(read_dir) = std::fs::read_dir(cache_root) else {
        // Never opened yet, or the data directory itself is not there — nothing to
        // sweep, and not a failure either.
        return Ok(());
    };

    let mut entries: Vec<(std::path::PathBuf, std::time::SystemTime, u64)> = Vec::new();
    for entry in read_dir.flatten() {
        if entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            let (size, newest) = dir_stats(&entry.path());
            entries.push((entry.path(), newest, size));
        }
    }

    let now = std::time::SystemTime::now();
    let retention =
        std::time::Duration::from_secs(u64::from(EXTRACTION_CACHE_RETENTION_DAYS) * 24 * 60 * 60);
    entries.retain(|(path, newest, _)| {
        let age = now.duration_since(*newest).unwrap_or_default();
        let expired = EXTRACTION_CACHE_RETENTION_DAYS == 0 || age > retention;
        if expired {
            let _ = std::fs::remove_dir_all(path);
        }
        !expired
    });

    entries.sort_by_key(|(_, newest, _)| *newest);
    let cap_bytes = EXTRACTION_CACHE_TOTAL_CAP_MB * BYTES_PER_MEBIBYTE;
    let mut total: u64 = entries.iter().map(|(_, _, size)| size).sum();
    let mut index = 0;
    while total > cap_bytes && index < entries.len() {
        let (path, _, size) = &entries[index];
        if std::fs::remove_dir_all(path).is_ok() {
            total = total.saturating_sub(*size);
        }
        index += 1;
    }
    Ok(())
}
