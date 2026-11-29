use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// Removes codepack's own redaction placeholders from `line`, leaving what redaction
/// did not put there.
///
/// The spans come from `codepack-security`, which writes them, rather than from a list
/// restated here: a labelled bundle spells them `<REDACTED:s1>`, and a copy that knew
/// only the plain shapes would read every label as a leftover credential and call a
/// clean bundle dirty. The match is exact, so a crafted `<REDACTED>real-secret-value>`
/// does not disappear wholesale from the residue — the value stays, and `verify` gets to
/// judge it.
fn without_placeholders(line: &str) -> String {
    let mut residue = String::with_capacity(line.len());
    let mut cursor = 0usize;
    for (start, end) in codepack_security::placeholder_spans(line) {
        residue.push_str(&line[cursor..start]);
        residue.push(' ');
        cursor = end;
    }
    residue.push_str(&line[cursor..]);
    residue
}

/// The shortest run of alphanumerics `verify` still treats as possibly-a-secret once
/// placeholders are removed. Below this a leftover is a label or a word, not a
/// credential; `codepack-security`'s own entropy detector uses a comparable floor.
const RESIDUAL_SECRET_MIN_RUN: usize = 12;

/// True when the **raw bundle line** a finding points at cannot be carrying a
/// credential, so the scanner fired on something other than a secret.
///
/// The line as it sits in the bundle is the signal, not the finding's message:
/// `Finding::message` is redacted on the way out for *every* finding, real or not, so it
/// cannot tell the two apart. What the bundle actually contains can.
///
/// After codepack's own redaction markers are stripped, a line with no alphanumeric run
/// at least [`RESIDUAL_SECRET_MIN_RUN`] long has nothing credential-shaped left in it.
/// That single rule covers both ways a clean bundle used to look dirty:
///
/// * `<REDACTED_SECRET_LINE>` — redaction did its job, and the marker exists precisely
///   because the secret is gone.
/// * `Secret redaction is applied to command output.` — codepack's own report header,
///   which trips the keyword cascade on the word *Secret* while holding no value at all.
///
/// A line where redaction genuinely failed still carries the raw value, that value has a
/// long run, and the finding is reported — which is the case `verify` exists for.
///
/// Known limit, consistent with Q18: a short, word-shaped credential (`hunter2`) has no
/// long run either and is dismissed here. Telling that apart from an ordinary word by
/// shape alone is not possible, and the project already records that trade-off.
pub(super) fn is_not_credential_shaped(raw_line: &str) -> bool {
    // Whole placeholders come out, labels and all, so nothing redaction introduced can
    // be mistaken for a leftover. `>` is not alphanumeric, so whatever is left of an
    // unrecognised bracket breaks a run rather than extending one.
    let residue = without_placeholders(raw_line);

    let mut run = 0usize;
    for character in residue.chars() {
        if character.is_ascii_alphanumeric() {
            run += 1;
            if run >= RESIDUAL_SECRET_MIN_RUN {
                return false;
            }
        } else {
            run = 0;
        }
    }
    true
}

/// A finding's file, spelled with backslashes and often a leading `.\`, as a relative path.
fn bundle_relative(file: &str) -> PathBuf {
    file.replace('\\', "/")
        .trim_start_matches("./")
        .split('/')
        .collect()
}

/// Every `(file, line)` a finding points at, read with **one pass per file**.
///
/// `verify` looks at bundles that arrived from elsewhere, so a per-finding re-read would be
/// a quadratic path a sender can aim on purpose. Streamed line by line, so a file does not
/// have to fit in memory — only the handful of lines actually asked about.
///
/// A line that cannot be read is absent from the map: a finding whose line cannot be
/// checked counts as content, the safe direction, since an unreadable line is not
/// evidence that redaction worked.
pub(super) fn bundle_lines<'a>(
    root: &Path,
    findings: impl Iterator<Item = &'a codepack_security::Finding>,
) -> HashMap<(String, usize), String> {
    let mut wanted: HashMap<String, BTreeSet<usize>> = HashMap::new();
    for finding in findings {
        if let Some(line) = finding.line {
            wanted.entry(finding.file.clone()).or_default().insert(line);
        }
    }

    let mut lines = HashMap::new();
    for (file, numbers) in wanted {
        let Ok(handle) = std::fs::File::open(root.join(bundle_relative(&file))) else {
            continue;
        };
        let mut reader = std::io::BufReader::new(handle);
        let mut current = 0usize;
        let mut buffer = String::new();
        // `numbers` is ordered, so one forward pass answers all of them.
        for wanted_line in numbers {
            while current < wanted_line {
                buffer.clear();
                match std::io::BufRead::read_line(&mut reader, &mut buffer) {
                    Ok(0) => break,
                    Ok(_) => current += 1,
                    // Not valid UTF-8, or unreadable: the rest of this file is skipped,
                    // and the affected findings count as content.
                    Err(_) => break,
                }
            }
            if current == wanted_line {
                lines.insert(
                    (file.clone(), wanted_line),
                    buffer.trim_end_matches(['\n', '\r']).to_string(),
                );
            }
        }
    }
    lines
}

/// True when a bundle-relative path is a file codepack itself generated from
/// already-redacted data, rather than a place the source project's bytes land.
///
/// `03_text_dump.txt` and `02_git.txt` are deliberately **not** in this set even though
/// codepack writes them: the first concatenates the project's own file contents and the
/// second carries git output, so a redaction failure would surface in exactly those two.
/// Treating them as generated would blind the check where it matters most.
pub(super) fn is_generated_artifact(file: &str) -> bool {
    // Findings report paths with backslashes and often a leading `.\`; normalise both
    // before matching so the classification does not depend on that spelling.
    let normalised = file.replace('\\', "/");
    let path = normalised
        .trim_start_matches("./")
        .trim_start_matches('/')
        .to_ascii_lowercase();

    path.starts_with("reports/insights/")
        || path == "manifest.json"
        || path == "project_profile.json"
        || path == "index.md"
        || path == "reports/01_structure.txt"
        || path == "report_plugins.json"
}
