//! The text files of a result folder that are about the run itself.

use crate::model::{InventoryReport, SectionRecord, Status};

pub(crate) fn readme(report: &InventoryReport) -> String {
    let secrets = if report.include_secrets {
        "SECRETS\\ (or SECRETS/) holds what must not be shared: Wi-Fi passwords, disk-encryption\n\
         \x20 recovery keys, product keys, and configuration files or registry exports that\n\
         \x20 carry credentials. Keep it on encrypted storage, not on the disk you will wipe."
    } else {
        "There is no SECRETS folder: this run was asked not to include secrets, so no\n\
         \x20 password, recovery key or product key was read."
    };
    format!(
        "SYSTEM INVENTORY\n\
         ================\n\
         \n\
         A record of this computer's hardware, settings, software and data, made before\n\
         reinstalling the system or moving to a new computer. It only read: nothing was\n\
         installed, changed or sent anywhere.\n\
         \n\
         Computer : {host} ({os}, {arch})\n\
         Made     : {started} (times in this folder are UTC unless stated)\n\
         Rights   : {rights}\n\
         \n\
         WHAT IS WHERE\n\
         -------------\n\
         Summary.txt           one line per section: what worked, what was skipped and why\n\
         Full_Report.txt       every section's listing in one file\n\
         Combined_Report.txt   the full report plus the exported lists (programs, packages)\n\
         report.json           the same facts for a program to read (schema_version {schema})\n\
         sections\\NN_<name>.txt  one file per section, in the order they ran\n\
         backup\\<category>\\     files worth restoring: drivers, Wi-Fi profiles, bookmarks,\n\
         \x20                       registry exports, configuration, certificates, scheduled\n\
         \x20                       tasks, power plans, package lists\n\
         diagnostics\\          generated reports (battery, energy, group policy)\n\
         {secrets}\n\
         \n\
         BOOKMARKS\n\
         ---------\n\
         Browser bookmark files are copied exactly as they are. A bookmarked address can\n\
         carry a token or a session in its query string, so treat backup\\bookmarks as\n\
         private before you share this folder.\n\
         \n\
         HOW TO RESTORE\n\
         --------------\n\
         Each section's file ends with the command or step that restores what it saved.\n\
         The usual order after a clean install: drivers, then package lists (programs),\n\
         then configuration files, then browser bookmarks and Wi-Fi profiles.\n\
         Do not import a whole registry export into a new system; take only the branches\n\
         of the programs you reinstalled.\n\
         \n\
         A section marked 'not available' has no equivalent on {os}; one marked 'skipped'\n\
         needed rights this run did not have. Neither was guessed at.\n",
        host = report.host,
        os = report.os.label(),
        arch = report.arch,
        started = report.started_at,
        rights = if report.elevated {
            "administrator / root"
        } else {
            "a normal user: sections that need administrator rights were skipped"
        },
        schema = report.schema_version,
        secrets = secrets,
    )
}

pub(crate) fn secrets_readme() -> &'static str {
    "SECRETS - KEEP THIS FOLDER PRIVATE\n\
     ==================================\n\
     \n\
     Everything here lets someone else join your networks, unlock your disks or reuse your\n\
     licences. It is kept apart from the reports on purpose, which hold none of it.\n\
     \n\
     - Copy this folder to encrypted storage or a password manager.\n\
     - Do not keep it on the disk you are about to erase, and do not send it anywhere.\n\
     - Delete it as soon as everything is restored.\n\
     - On Windows this folder keeps the permissions of the place it was written to\n\
     \x20 (inherited access rules), so anyone who can open that place can open it too.\n\
     \x20 Only Linux and macOS restrict it to your user. Move it somewhere private.\n"
}

pub(crate) fn summary(report: &InventoryReport) -> String {
    let counts = &report.counts;
    let mut text = format!(
        "SUMMARY - {host} ({os}) - {started}\n\
         finished {finished}, {seconds:.1} s{cancelled}\n\
         ok {ok}, partial {partial}, failed {failed}, timed out {timed}, skipped {skipped}, \
         not available {unavailable}, cancelled {cancelled_count}\n\
         \n",
        host = report.host,
        os = report.os.label(),
        started = report.started_at,
        finished = report.finished_at,
        seconds = report.duration_ms as f64 / 1000.0,
        cancelled = if report.cancelled { " (cancelled)" } else { "" },
        ok = counts.ok,
        partial = counts.partial,
        failed = counts.failed,
        timed = counts.timed_out,
        skipped = counts.skipped,
        unavailable = counts.unavailable,
        cancelled_count = counts.cancelled,
    );
    for record in &report.sections {
        text.push_str(&summary_line(record));
        text.push('\n');
    }
    text
}

fn summary_line(record: &SectionRecord) -> String {
    let mut line = format!(
        "{:>2}. [{:<13}] {} ({:.1} s)",
        record.index,
        record.status.label(),
        record.title,
        record.duration_ms as f64 / 1000.0
    );
    if let Some(reason) = &record.reason {
        line.push_str(" - ");
        line.push_str(reason);
    }
    line
}

pub(crate) fn banner(title: &str) -> String {
    format!(
        "\n==============================================\n   {title}\n==============================================\n"
    )
}

pub(crate) fn section_file(record: &SectionRecord, started_at: &str, body: &str) -> String {
    let mut text = format!(
        "{}\nsection: {}   status: {}   {:.1} s   started {}\n",
        record.title,
        record.id,
        record.status.label(),
        record.duration_ms as f64 / 1000.0,
        started_at
    );
    if let Some(reason) = &record.reason {
        text.push_str(&format!("note: {reason}\n"));
    }
    text.push_str("----------------------------------------------\n");
    text.push_str(body);
    if !body.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// The status and reason of a section that did not run, as the body of its file.
pub(crate) fn not_run_body(status: Status, reason: &str) -> String {
    format!("This section did not run ({}): {reason}\n", status.label())
}
