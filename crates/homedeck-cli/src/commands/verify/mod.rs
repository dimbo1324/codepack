//! `homedeck verify <bundle>` — re-scanning a bundle that has already been produced.
//!
//! ## Why the command exists
//!
//! Everything else in this product asks the pipeline to be trustworthy. This asks the
//! *artifact* to prove it, which is a different and weaker assumption: it opens the file
//! that actually exists and reports what is inside it, whatever produced it and whatever
//! options were used.
//!
//! That makes it useful to two people rather than one. The person who built the bundle
//! gets a check that is independent of the run that built it. The person **receiving**
//! one gets the only check they can perform at all — they were not there when it was
//! made, and until now had nothing to do but trust the sender.
//!
//! ## What it accepts
//!
//! A single `.zip`, `.7z` or `.rar` archive (reading RAR needs an installed RAR tool),
//! a split archive-set directory (recognised by `ARCHIVE_SET_MANIFEST.json`), or an
//! already-extracted bundle folder. Which one it is gets decided by looking, not by a
//! flag: a person holding a file they were sent should not have to know the vocabulary
//! of the tool that made it.
//!
//! ## Extraction safety
//!
//! Archives are unpacked through `homedeck_archive::extract_bundle`, the one
//! traversal-checked and size-bounded path every reader shares, into a temporary
//! directory that is removed on every exit path. A bundle is by definition a file from somewhere else, so
//! this is the one command in the binary whose input is genuinely untrusted; it does not
//! get its own second implementation of that defence (invariant I7).
//!
//! ## Why findings are split into two groups
//!
//! A homedeck bundle carries the exported project *and* homedeck's own reports about it.
//! Scanning both together and presenting one list makes every clean bundle look dirty:
//! `06_security_scan.txt` contains the literal placeholder `<REDACTED_SECRET_LINE>`,
//! which re-trips the keyword cascade, and `manifest.json` embeds absolute paths, which
//! trip the entropy detector. Measured on a two-file toy project, that is two dozen
//! findings for a bundle that is provably clean — and a verdict nobody can act on is
//! worse than no verdict, because the reader learns to skim it.
//!
//! So a finding is kept out of the verdict when **either** of two things is true:
//!
//! * it sits in a file homedeck generated from already-redacted data
//!   ([`is_generated_artifact`]: `reports/insights/`, `manifest.json`,
//!   `PROJECT_PROFILE.json`, `INDEX.md`, `reports/01_structure.txt`); or
//! * the line it points at, *as it exists in the bundle*, holds nothing
//!   credential-shaped ([`is_not_credential_shaped`]).
//!
//! The second test is what makes `reports/03_text_dump.txt` and `reports/02_git.txt`
//! safe to leave in the verdict even though homedeck writes them too. Those two carry
//! the project's own bytes, so a redaction failure must be caught there — and it is,
//! because a leaked value is credential-shaped, while a `<REDACTED_SECRET_LINE>` marker
//! or a header sentence containing the word *Secret* is not.
//!
//! Nothing is hidden. Both groups are counted and both are printed; the split says
//! *where* a finding is, and only the verdict is narrowed. A bundle that is not a
//! homedeck bundle has no recognisable generated paths, so all of it is content — the
//! safe direction.

mod human;
mod lines;
mod open;

use std::path::Path;

use homedeck_core::CancellationToken;
use homedeck_security::{FindingKind, scan_project};
use serde::Serialize;

use crate::cli::VerifyArgs;
use crate::error::Result;
use crate::exit::Outcome;
use crate::output::{self, Format};

use human::print_human;
use lines::{bundle_lines, is_generated_artifact, is_not_credential_shaped};
use open::{collect_files, open};

#[derive(Debug, Serialize)]
pub(crate) struct VerifyReport {
    /// The path as the user gave it, so the output names the thing they asked about.
    pub bundle: String,
    /// `zip`, `7z`, `rar`, `archive_set` or `directory` — what the path turned out to be.
    pub bundle_kind: &'static str,
    pub scanned_files: usize,
    /// True when the bundle's tree is deeper than [`open::MAX_BUNDLE_DEPTH`], so parts of it
    /// were never read. A clean verdict then covers less than the whole bundle, and
    /// saying so is the entire point of the field. Absent from the payload when false —
    /// additive, so no schema bump.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub depth_truncated: bool,
    /// Counted over the exported content only — the numbers the verdict is based on.
    pub summary: Summary,
    /// Findings in the exported project's own content. These drive the exit code.
    pub findings: Vec<ReportedFinding>,
    /// Findings inside homedeck's own generated reports and metadata. Reported in full,
    /// but kept out of the verdict — see the module docs for why.
    pub generated_findings: Vec<ReportedFinding>,
    pub suppressed: Vec<crate::allow::SuppressedFinding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowlist: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Summary {
    pub sensitive_files: usize,
    pub potential_secrets: usize,
    pub risky_code: usize,
    /// Files scanned only up to `ABSOLUTE_MAX_TEXT_FILE_READ_BYTES`, not in full.
    pub partial_scans: usize,
    pub total_findings: usize,
    pub critical: usize,
}

#[derive(Debug, Serialize)]
pub(crate) struct ReportedFinding {
    pub kind: &'static str,
    pub severity: String,
    pub confidence: String,
    /// Relative to the bundle root, so it reads as a location *inside the bundle*
    /// rather than as a path on whoever's machine ran the check.
    pub file: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    pub rule: String,
    pub message: String,
    pub fingerprint: String,
}

pub(crate) fn run(args: &VerifyArgs, format: Format) -> Result<Outcome> {
    let report = build(&args.bundle, args.allowlist_root.as_deref())?;

    if format.is_json() {
        output::emit_json("verify", &report)?;
    } else {
        print_human(&report);
    }

    Ok(if report.summary.critical > 0 {
        Outcome::CriticalSecretsFound
    } else {
        Outcome::Success
    })
}

fn build(bundle: &Path, allowlist_root: Option<&Path>) -> Result<VerifyReport> {
    let cancel = CancellationToken::new();
    let opened = open(bundle)?;
    let root = opened.root();

    let (relative_files, depth_truncated) = collect_files(root)?;
    // No size limit: a limit is a statement about what is worth *shipping*, and this
    // command is looking at something already shipped. The same reasoning `scan` records
    // for `text_file_size_limit_enabled`.
    let result = scan_project(root, &relative_files, None, &cancel)?;

    let screened = match allowlist_root {
        Some(project_root) => match crate::allow::load(project_root)? {
            Some((path, index)) => crate::allow::screen(&result, &path, &index),
            None => crate::allow::Screened::unfiltered(&result),
        },
        None => crate::allow::Screened::unfiltered(&result),
    };

    Ok(assemble(
        bundle,
        opened.kind(),
        root,
        relative_files.len(),
        depth_truncated,
        &screened,
    ))
}

fn assemble(
    bundle: &Path,
    bundle_kind: &'static str,
    root: &Path,
    scanned_files: usize,
    depth_truncated: bool,
    screened: &crate::allow::Screened,
) -> VerifyReport {
    // Every line the findings point at, read in one pass over the files rather than one
    // pass per finding.
    let lines = bundle_lines(root, screened.findings.iter());
    let (generated, content): (Vec<_>, Vec<_>) = screened.findings.iter().partition(|finding| {
        is_generated_artifact(&finding.file)
            || finding
                .line
                .and_then(|line| lines.get(&(finding.file.clone(), line)))
                .is_some_and(|line| is_not_credential_shaped(line))
    });

    let critical = content
        .iter()
        .filter(|finding| finding.severity == "critical")
        .count();
    let count_of = |kind: FindingKind| content.iter().filter(|f| f.kind == kind).count();

    let report = |finding: &homedeck_security::Finding| ReportedFinding {
        kind: finding.kind.label(),
        severity: finding.severity.clone(),
        confidence: finding.confidence.clone(),
        file: finding.file.clone(),
        line: finding.line,
        rule: finding.rule.clone(),
        message: finding.message.clone(),
        fingerprint: crate::allow::fingerprint_of(finding),
    };

    VerifyReport {
        bundle: bundle.display().to_string(),
        bundle_kind,
        scanned_files,
        depth_truncated,
        summary: Summary {
            sensitive_files: count_of(FindingKind::SensitiveFile),
            potential_secrets: count_of(FindingKind::PotentialSecret),
            risky_code: count_of(FindingKind::RiskyCode),
            partial_scans: count_of(FindingKind::PartialScan),
            total_findings: content.len(),
            critical,
        },
        findings: content.iter().map(|finding| report(finding)).collect(),
        generated_findings: generated.iter().map(|finding| report(finding)).collect(),
        suppressed: screened.suppressed.clone(),
        allowlist: screened
            .allowlist_path
            .as_ref()
            .map(|path| path.display().to_string()),
    }
}

#[cfg(test)]
mod tests;
