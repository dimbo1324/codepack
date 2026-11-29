use crate::output;

use super::open::MAX_BUNDLE_DEPTH;
use super::{ReportedFinding, VerifyReport};

pub(super) fn print_human(report: &VerifyReport) {
    output::line(format!("Bundle:    {}", report.bundle));
    output::line(format!(
        "Contents:  {} file(s) ({})",
        report.scanned_files, report.bundle_kind
    ));
    if report.depth_truncated {
        // Before the verdict, not after it: a reader who stops at "Clean" must have
        // already been told the check did not cover everything.
        output::line(format!(
            "WARNING:   this bundle is nested deeper than {MAX_BUNDLE_DEPTH} levels, and              anything below that was NOT checked."
        ));
    }

    if let Some(path) = &report.allowlist {
        if report.suppressed.is_empty() {
            output::line(format!("Allowlist: {path} (nothing suppressed)"));
        } else {
            output::line(format!(
                "Allowlist: {path} — {} finding(s) accepted and not shown below",
                report.suppressed.len()
            ));
        }
    }
    output::line("");

    if report.findings.is_empty() {
        output::line("Clean: nothing found in this bundle's exported content.");
    } else {
        output::line(format!(
            "{} finding(s) in exported content: {} sensitive file(s), {} potential secret(s), {} risky code",
            report.summary.total_findings,
            report.summary.sensitive_files,
            report.summary.potential_secrets,
            report.summary.risky_code
        ));
        if report.summary.critical > 0 {
            output::line(format!("{} of them are critical.", report.summary.critical));
        }
        output::line("");
        print_findings(&report.findings);
    }

    // Always mentioned, never silently dropped: a reader must be able to see that a
    // second group exists and decide for themselves whether to look at it.
    if !report.generated_findings.is_empty() {
        output::line("");
        output::line(format!(
            "{} further finding(s) sit in codepack's own generated reports rather than in \
             the exported content. These are usually redaction placeholders and embedded \
             paths, and do not affect the verdict above.",
            report.generated_findings.len()
        ));
        print_findings(&report.generated_findings);
    }
}

fn print_findings(findings: &[ReportedFinding]) {
    for finding in findings {
        let location = match finding.line {
            Some(line) => format!("{}:{}", finding.file, line),
            None => finding.file.clone(),
        };
        output::line(format!(
            "  [{}] {} ({}) — {}",
            finding.severity, location, finding.rule, finding.message
        ));
        output::line(format!("           fingerprint: {}", finding.fingerprint));
    }
}
