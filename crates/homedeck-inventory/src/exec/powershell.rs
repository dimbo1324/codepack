use std::path::PathBuf;

use super::CommandSpec;

/// Runs before every script: UTF-8 without a byte-order mark both ways, so Cyrillic and
/// every other script survives, the console code page switched for the native tools that
/// follow it, no progress bars, and wide tables.
const PREAMBLE: &str = "$ErrorActionPreference='Continue';$ProgressPreference='SilentlyContinue';\
$WarningPreference='SilentlyContinue';\
$null = & \"$env:SystemRoot\\System32\\chcp.com\" 65001;\
$enc = New-Object System.Text.UTF8Encoding $false;\
[Console]::OutputEncoding=$enc;$OutputEncoding=$enc;";

/// `script` as a Windows PowerShell 5.1 command. Passed as `-EncodedCommand` rather than
/// `-Command`: the script reaches the interpreter byte for byte, with no quoting of its
/// own quotes, and cannot be cut off by the command-line parser.
pub(crate) fn powershell(script: &str) -> CommandSpec {
    let wrapped = format!("{PREAMBLE}& {{\n{script}\n}} | Out-String -Width 4096");
    encoded(&wrapped)
}

pub(super) fn preamble() -> &'static str {
    PREAMBLE
}

/// A script that already carries the preamble, as one `-EncodedCommand` invocation.
pub(super) fn encoded(wrapped: &str) -> CommandSpec {
    CommandSpec::new(
        &executable().display().to_string(),
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-OutputFormat",
            "Text",
            "-EncodedCommand",
            &encode(wrapped),
        ],
    )
}

fn executable() -> PathBuf {
    std::env::var_os("SystemRoot")
        .map(|root| {
            PathBuf::from(root)
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe")
        })
        .filter(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from("powershell.exe"))
}

/// Base64 of the UTF-16LE text, which is what `-EncodedCommand` takes.
pub(super) fn encode(script: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = script
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let first = u32::from(chunk[0]);
        let second = chunk.get(1).copied().map_or(0, u32::from);
        let third = chunk.get(2).copied().map_or(0, u32::from);
        let group = (first << 16) | (second << 8) | third;
        text.push(ALPHABET[(group >> 18) as usize & 63] as char);
        text.push(ALPHABET[(group >> 12) as usize & 63] as char);
        text.push(if chunk.len() > 1 {
            ALPHABET[(group >> 6) as usize & 63] as char
        } else {
            '='
        });
        text.push(if chunk.len() > 2 {
            ALPHABET[group as usize & 63] as char
        } else {
            '='
        });
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_encoding_matches_a_known_vector() {
        // "Hi" in UTF-16LE is 48 00 69 00.
        assert_eq!(encode("Hi"), "SABpAA==");
        assert_eq!(encode(""), "");
        assert_eq!(encode("a"), "YQA=");
    }

    #[test]
    fn a_script_travels_as_a_single_encoded_argument() {
        let spec = powershell("Get-Date");
        assert!(spec.args.iter().any(|arg| arg == "-EncodedCommand"));
        assert!(spec.args.iter().all(|arg| !arg.contains("Get-Date")));
    }
}
