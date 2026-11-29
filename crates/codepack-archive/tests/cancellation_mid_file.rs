//! Cancelling while a single very large file is being packed interrupts it: both
//! writers read each member through `CancellableRead`, which checks the token on every
//! `read`, so there is no window in which a lone huge member is uninterruptible. Without
//! a second member there is no between-members checkpoint, so only a mid-copy check can
//! make these runs end early. `#[ignore]`-gated per `.ai/project/12-domain-rules.md`'s
//! opt-in rule for heavy tests, run in the same weekly job as `large_file_scan`
//! (`.github/workflows/perf-smoke-weekly.yml`).

use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use codepack_archive::{ArchiveError, ArchiveFormat, pack_files};
use codepack_core::CancellationToken;

/// Large enough that `io::copy`/`push_archive_entry` runs through many internal
/// buffer-sized iterations rather than finishing in one, so the cancel has a real window
/// to land inside the copy.
const HUGE_FILE_BYTES: u64 = 64 * 1024 * 1024;
const WRITE_CHUNK_BYTES: usize = 1024 * 1024;

/// A cheap, deterministic, non-trivially-compressible fill: real large files (images,
/// archives, binaries) do not compress away to almost nothing the way repeated bytes or
/// text would, and a writer that finishes suspiciously fast would narrow the window a
/// background cancel has to land inside the copy rather than before or after it.
fn pseudo_random_chunk(bytes: usize, seed: &mut u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes);
    while out.len() < bytes {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        out.extend_from_slice(&seed.to_le_bytes());
    }
    out.truncate(bytes);
    out
}

fn write_huge_file(path: &std::path::Path) {
    let mut file = std::fs::File::create(path).unwrap();
    let mut seed = 0x9E3779B97F4A7C15u64;
    let mut written = 0u64;
    while written < HUGE_FILE_BYTES {
        let remaining = (HUGE_FILE_BYTES - written) as usize;
        let chunk = pseudo_random_chunk(remaining.min(WRITE_CHUNK_BYTES), &mut seed);
        file.write_all(&chunk).unwrap();
        written += chunk.len() as u64;
    }
}

#[test]
#[ignore = "writes a 64 MiB fixture file and packs it twice; run explicitly or in the weekly job"]
fn cancelling_mid_copy_of_the_sole_member_interrupts_it_and_leaves_no_archive() {
    for format in [ArchiveFormat::Zip, ArchiveFormat::SevenZip] {
        let source = tempfile::tempdir().unwrap();
        let huge = source.path().join("huge.bin");
        write_huge_file(&huge);

        let out = tempfile::tempdir().unwrap();
        let archive = out.path().join(format!("bundle.{}", format.extension()));
        let cancel = CancellationToken::new();

        // Requested from another thread shortly after the call starts, so it lands
        // after the loop's pre-member check has passed and, for a file this size,
        // while the copy itself is still streaming.
        let cancel_from_elsewhere = cancel.clone();
        let canceller = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(5));
            cancel_from_elsewhere.cancel();
        });

        let result = pack_files(
            source.path(),
            &[PathBuf::from("huge.bin")],
            &archive,
            format,
            &cancel,
        );
        canceller.join().unwrap();

        assert!(
            matches!(result, Err(ArchiveError::Cancelled)),
            "{format:?}: a cancellation requested during the sole member's copy must \
             end the run as cancelled, got {result:?}"
        );
        assert!(!archive.exists(), "{format:?}: no archive may be left");
        let staging = out
            .path()
            .join(format!("bundle.{}.partial", format.extension()));
        assert!(
            !staging.exists(),
            "{format:?}: the staging file must be removed"
        );
    }
}
