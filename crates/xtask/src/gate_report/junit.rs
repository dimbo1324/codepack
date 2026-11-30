//! The JUnit XML document written beside the `tests` section's log.

use std::time::Duration;

/// A minimal JUnit XML document for the whole `cargo test --workspace` run: one
/// `<testsuite>`, one `<testcase>` per failed test named by cargo's own `failures:`
/// block. Every workspace test that passed is folded into the suite's own
/// pass/fail counts rather than listed individually — cargo's captured output never
/// names a *passing* test by its full path across every binary, only a per-binary count,
/// so a per-test `<testcase>` for everything that passed would mean re-deriving what
/// cargo already decided not to print.
pub(super) fn junit_xml(stdout: &str, elapsed: Duration, failed_tests: &[String]) -> String {
    let (total, failed_count) = total_test_counts(stdout);
    // A real total beats a guess, but cargo's own summary lines are only as reliable as
    // its output format staying stable; falling back to what is known for certain — at
    // least the named failures — keeps the count from silently reading as "no tests ran"
    // if that format ever changes underneath this parser.
    let total = total.max(failed_tests.len());
    let failed_count = failed_count.max(failed_tests.len());

    let mut cases = String::new();
    for name in failed_tests {
        cases.push_str(&format!(
            "    <testcase name=\"{}\">\n      <failure/>\n    </testcase>\n",
            xml_escape(name)
        ));
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <testsuites>\n\
         \x20 <testsuite name=\"cargo test --workspace\" tests=\"{total}\" \
         failures=\"{failed_count}\" time=\"{:.3}\">\n{cases}\x20 </testsuite>\n\
         </testsuites>\n",
        elapsed.as_secs_f64()
    )
}

/// Sums every binary's own `test result: ok. N passed; M failed; ...` line — cargo
/// prints one per test binary in the workspace, never a workspace-wide total, so the
/// JUnit total has to be added up from all of them by hand.
pub(super) fn total_test_counts(stdout: &str) -> (usize, usize) {
    let mut passed_total = 0usize;
    let mut failed_total = 0usize;
    for line in stdout.lines() {
        let Some(rest) = line.trim_start().strip_prefix("test result: ") else {
            continue;
        };
        let Some(after_status) = rest.split_once(". ") else {
            continue;
        };
        for field in after_status.1.split(';') {
            let field = field.trim();
            if let Some(count) = field.strip_suffix(" passed") {
                passed_total += count.trim().parse::<usize>().unwrap_or(0);
            } else if let Some(count) = field.strip_suffix(" failed") {
                failed_total += count.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }
    (passed_total + failed_total, failed_total)
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
