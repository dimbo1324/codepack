//! Text decoding shared by the text dump and the single-file export: the legacy
//! six-encoding fallback chain, and a bounded sample read for binary detection.

use std::fs;
use std::io::Read;
use std::path::Path;

use homedeck_scanner::BINARY_SAMPLE_BYTES;

/// Decodes `raw` with the legacy six-encoding fallback chain; see `text_dump`'s module
/// docs for why `had_errors` stands in for a Python decode failure.
pub(crate) fn decode_best_effort(raw: &[u8]) -> (String, &'static str) {
    if let Ok(text) = std::str::from_utf8(raw) {
        return (text.to_string(), "utf-8");
    }
    if let Some(stripped) = raw.strip_prefix(&[0xEF, 0xBB, 0xBF])
        && let Ok(text) = std::str::from_utf8(stripped)
    {
        return (text.to_string(), "utf-8-sig");
    }

    let (text, _, had_errors) = encoding_rs::WINDOWS_1251.decode(raw);
    if !had_errors {
        return (text.into_owned(), "cp1251");
    }
    let (text, _, had_errors) = encoding_rs::IBM866.decode(raw);
    if !had_errors {
        return (text.into_owned(), "cp866");
    }
    if raw.len().is_multiple_of(2) {
        let decoder = if raw.starts_with(&[0xFF, 0xFE]) {
            encoding_rs::UTF_16LE
        } else if raw.starts_with(&[0xFE, 0xFF]) {
            encoding_rs::UTF_16BE
        } else {
            encoding_rs::UTF_16LE
        };
        let (text, _, had_errors) = decoder.decode(raw);
        if !had_errors {
            return (text.into_owned(), "utf-16");
        }
    }

    let text: String = raw.iter().map(|&byte| byte as char).collect();
    (text, "latin-1(replace)")
}

/// Reads only the first [`BINARY_SAMPLE_BYTES`] bytes — the same bound
/// `homedeck_security::scan_project` reads a size cap against, avoiding a full read of
/// a large binary file just to classify it.
pub(crate) fn peek_sample(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let mut buffer = vec![0u8; BINARY_SAMPLE_BYTES];
    let read = file.read(&mut buffer)?;
    buffer.truncate(read);
    Ok(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_is_taken_as_is() {
        assert_eq!(
            decode_best_effort("привет".as_bytes()),
            ("привет".to_string(), "utf-8")
        );
    }

    #[test]
    fn a_utf8_bom_still_decodes_as_utf8() {
        let raw = [&[0xEF, 0xBB, 0xBF][..], b"abc"].concat();
        let (text, encoding) = decode_best_effort(&raw);
        assert_eq!(encoding, "utf-8");
        assert!(text.ends_with("abc"));
    }

    #[test]
    fn cp1251_cyrillic_decodes() {
        let (text, encoding) = decode_best_effort(&[0xEF, 0xF0, 0xE8]);
        assert_eq!(encoding, "cp1251");
        assert_eq!(text, "при");
    }

    #[test]
    fn a_short_file_yields_a_short_sample_and_a_missing_one_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("small.txt");
        fs::write(&path, b"abc").unwrap();
        assert_eq!(peek_sample(&path).unwrap(), b"abc");
        assert!(peek_sample(&dir.path().join("absent.txt")).is_err());
    }

    #[test]
    fn the_sample_is_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("big.bin");
        fs::write(&path, vec![b'a'; BINARY_SAMPLE_BYTES * 3]).unwrap();
        assert_eq!(peek_sample(&path).unwrap().len(), BINARY_SAMPLE_BYTES);
    }
}
