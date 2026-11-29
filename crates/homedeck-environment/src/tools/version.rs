//! Reducing a tool's output to a version number. Nothing else the tool printed is kept,
//! so whatever a wrapper or a runtime echoes cannot reach the report (invariant I3).

use crate::masking;

const MAX_VERSION_CHARS: usize = 48;
/// The Java launcher repeats its option variables, which may hold passwords, before
/// anything else.
const ECHO_LINE_PREFIX: &str = "Picked up ";

pub(super) fn parse(output: &str, marker: Option<&str>) -> Option<String> {
    let lines = || {
        output
            .lines()
            .filter(|line| !line.starts_with(ECHO_LINE_PREFIX))
    };
    marker
        .and_then(|marker| {
            lines()
                .filter_map(|line| line.split_once(marker))
                .find_map(|(_, rest)| find_in_line(rest))
        })
        .or_else(|| lines().find_map(find_in_line))
}

/// The first `digits(.digits)+` run, with any directly attached suffix such as
/// `.windows.1` or `-beta.2`.
fn find_in_line(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let digits_end = |from: usize| {
        from + bytes[from..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count()
    };
    let mut start = 0;
    while start < bytes.len() {
        if !bytes[start].is_ascii_digit() {
            start += 1;
            continue;
        }
        let mut end = digits_end(start);
        let mut dotted = false;
        while bytes.get(end) == Some(&b'.') && bytes.get(end + 1).is_some_and(u8::is_ascii_digit) {
            end = digits_end(end + 1);
            dotted = true;
        }
        if dotted {
            return Some(with_suffix(line, start, end));
        }
        start = end;
    }
    None
}

fn with_suffix(line: &str, start: usize, core_end: usize) -> String {
    let suffix_len = line[core_end..]
        .bytes()
        .take_while(|byte| byte.is_ascii_alphanumeric() || b".+_-".contains(byte))
        .count();
    let end = (core_end + suffix_len).min(start + MAX_VERSION_CHARS);
    let full = line[start..end].trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
    if masking::text(full) == full {
        full.to_string()
    } else {
        // Digits and dots alone cannot carry what the suffix did.
        line[start..core_end.min(start + MAX_VERSION_CHARS)].to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_banners_yield_their_version() {
        for (banner, expected) in [
            ("git version 2.44.0.windows.1", "2.44.0.windows.1"),
            ("rustc 1.90.0 (1159e78c4 2025-09-14)", "1.90.0"),
            ("v22.11.0\n", "22.11.0"),
            ("Python 3.12.1", "3.12.1"),
            (
                "pip 24.0 from /usr/lib/python3.12/site-packages/pip (python 3.12)",
                "24.0",
            ),
            ("go version go1.22.4 windows/amd64", "1.22.4"),
            ("openjdk version \"21.0.1\" 2023-10-17", "21.0.1"),
            ("javac 17.0.9", "17.0.9"),
            ("8.0.100\n", "8.0.100"),
            (
                "gcc (x86_64-posix-seh-rev0, Built by MinGW-W64 project) 14.2.0",
                "14.2.0",
            ),
            ("Docker version 27.3.1, build ce12230", "27.3.1"),
            (
                "Client Version: v1.31.0\nKustomize Version: v5.4.2",
                "1.31.0",
            ),
            ("PHP 8.3.0 (cli) (built: Nov 21 2023)", "8.3.0"),
            (
                "ruby 3.2.2 (2023-03-30 revision e51014f9c0) [x64-mingw-ucrt]",
                "3.2.2",
            ),
            ("\nRAR 7.01   Copyright (c) 1993-2024", "7.01"),
            ("\n7-Zip 23.01 (x64) : Copyright (c) 1999-2023", "23.01"),
            ("tool 2.0.0-beta.1+build.7.", "2.0.0-beta.1+build.7"),
        ] {
            assert_eq!(parse(banner, None).as_deref(), Some(expected), "{banner}");
        }
    }

    #[test]
    fn a_marker_selects_the_version_that_follows_it() {
        let banner = "swift-driver version: 1.87.1 Apple Swift version 5.9.2 (swiftlang)";

        assert_eq!(
            parse(banner, Some("Swift version ")).as_deref(),
            Some("5.9.2")
        );
        assert_eq!(
            parse("swift 6.0.1", Some("Swift version ")).as_deref(),
            Some("6.0.1")
        );
    }

    #[test]
    fn output_without_a_dotted_number_has_no_version() {
        for output in ["", "command not found", "error 9009", "build 20240101"] {
            assert_eq!(parse(output, None), None, "{output}");
        }
    }

    #[test]
    fn echoed_option_variables_are_skipped() {
        let output = "Picked up JAVA_TOOL_OPTIONS: -Dhost=10.1.2.3 -Dpassword=9.9.9\n\
                      openjdk version \"21.0.1\"";

        assert_eq!(parse(output, None).as_deref(), Some("21.0.1"));
    }

    #[test]
    fn a_suffix_that_looks_secret_is_cut_off() {
        let token = ["gh", "p_", "R7kQ2mXv9LpW4tYz8NbC1dHfJ6sA3eUgT5oi"].concat();

        let version = parse(&format!("tool 1.2.3-{token}"), None).unwrap();

        assert_eq!(version, "1.2.3");
    }

    #[test]
    fn a_version_is_never_longer_than_the_limit() {
        let banner = format!("tool 1.{}", "2.".repeat(200));

        assert!(parse(&banner, None).unwrap().len() <= MAX_VERSION_CHARS);
    }
}
