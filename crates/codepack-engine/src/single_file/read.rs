//! Reading one source file, bounded by the text size limit.

use std::fs;
use std::io::Read;
use std::path::Path;

use codepack_scanner::looks_binary;

use crate::decode::{decode_best_effort, peek_sample};

/// Why a file's text is not in the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Skip {
    Binary,
    TooLarge,
    Unreadable,
}

/// Judges a file without reading it whole: its size, its type and its first bytes.
pub(super) fn classify(path: &Path, planned_size: u64, size_limit: u64) -> Result<(), Skip> {
    if planned_size > size_limit {
        return Err(Skip::TooLarge);
    }
    // A file swapped for a link after planning is not followed (invariant I7).
    if !fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file()) {
        return Err(Skip::Unreadable);
    }
    match peek_sample(path) {
        Ok(sample) if looks_binary(&sample) => Err(Skip::Binary),
        Ok(_) => Ok(()),
        Err(_) => Err(Skip::Unreadable),
    }
}

pub(super) fn read_text(path: &Path, planned_size: u64, size_limit: u64) -> Result<String, Skip> {
    classify(path, planned_size, size_limit)?;
    let mut raw = Vec::new();
    // One byte past the limit shows a file that grew since it was planned, without
    // ever holding more than that in memory.
    fs::File::open(path)
        .and_then(|file| {
            file.take(size_limit.saturating_add(1))
                .read_to_end(&mut raw)
        })
        .map_err(|_| Skip::Unreadable)?;
    if raw.len() as u64 > size_limit {
        return Err(Skip::TooLarge);
    }
    Ok(decode_best_effort(&raw).0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_grew_past_the_limit_since_planning_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        fs::write(&path, "x".repeat(64)).unwrap();

        assert_eq!(read_text(&path, 4, 16), Err(Skip::TooLarge));
        assert_eq!(read_text(&path, 64, 16), Err(Skip::TooLarge));
        assert_eq!(read_text(&path, 64, 64), Ok("x".repeat(64)));
    }

    #[test]
    fn binary_and_missing_files_are_told_apart() {
        let dir = tempfile::tempdir().unwrap();
        let binary = dir.path().join("a.bin");
        fs::write(&binary, [0u8, 1, 0, 2]).unwrap();

        assert_eq!(read_text(&binary, 4, 16), Err(Skip::Binary));
        assert_eq!(
            read_text(&dir.path().join("gone"), 4, 16),
            Err(Skip::Unreadable)
        );
        assert_eq!(read_text(dir.path(), 4, 16), Err(Skip::Unreadable));
    }
}
