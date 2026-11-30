//! Linux accounts, updates, certificates and scheduled jobs.

use std::fs;
use std::path::Path;

use crate::ctx::Ctx;
use crate::error::SectionResult;
use crate::exec::CommandSpec;

pub(super) fn local_users(ctx: &mut Ctx<'_>) -> SectionResult {
    // Names, ids and shells only: the password field is never shown.
    let passwd = fs::read_to_string("/etc/passwd").unwrap_or_default();
    ctx.ok_step();
    for line in passwd.lines() {
        let f: Vec<&str> = line.split(':').collect();
        if f.len() >= 7 && f[2].parse::<u32>().is_ok_and(|uid| uid == 0 || uid >= 1000) {
            ctx.line(&format!(
                "{} uid={} gid={} home={} shell={}",
                f[0], f[2], f[3], f[5], f[6]
            ));
        }
    }
    Ok(())
}

pub(super) fn local_groups(ctx: &mut Ctx<'_>) -> SectionResult {
    let groups = fs::read_to_string("/etc/group").unwrap_or_default();
    ctx.ok_step();
    for line in groups.lines() {
        let f: Vec<&str> = line.split(':').collect();
        if f.len() >= 4 && (!f[3].is_empty() || f[2].parse::<u32>().is_ok_and(|g| g >= 1000)) {
            ctx.line(&format!("{} gid={} members={}", f[0], f[2], f[3]));
        }
    }
    Ok(())
}

/// The first package database that answers, as a listing and as CSV.
pub(super) fn certificates(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ok_step();
    for folder in [
        "/usr/local/share/ca-certificates",
        "/etc/pki/ca-trust/source/anchors",
    ] {
        ctx.heading(folder);
        let mut any = false;
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            any = true;
            ctx.copy_file_to("certificates", &entry.path(), None);
        }
        if !any {
            ctx.line("none added by hand");
        }
    }
    ctx.note("restore with: copy the files back, then update-ca-certificates (Debian) or update-ca-trust (Fedora)");
    Ok(())
}

pub(super) fn updates(ctx: &mut Ctx<'_>) -> SectionResult {
    for log in [
        "/var/log/apt/history.log",
        "/var/log/pacman.log",
        "/var/log/dnf.log",
    ] {
        if let Ok(text) = fs::read_to_string(log) {
            ctx.heading(&format!("{log} (last 80 lines)"));
            let lines: Vec<&str> = text.lines().collect();
            for line in &lines[lines.len().saturating_sub(80)..] {
                ctx.line(line);
            }
            ctx.ok_step();
        }
    }
    if let Some(list) = ctx.cmd_data("rpm", &["-qa", "--last"]) {
        ctx.heading("rpm packages, most recent first");
        for line in list.lines().take(60) {
            ctx.line(line);
        }
    }
    Ok(())
}

pub(super) fn scheduled_tasks(ctx: &mut Ctx<'_>) -> SectionResult {
    if let Some(table) = ctx.cmd_data("crontab", &["-l"]) {
        ctx.heading("crontab of this user");
        ctx.line(table.trim_end());
        if let Some(path) = ctx.backup_path("scheduled_tasks", "crontab.txt") {
            let _ = fs::write(&path, table);
            if let Some(directory) = path.parent().map(Path::to_path_buf) {
                ctx.triage_dir(&directory, "scheduled_tasks");
            }
        }
    }
    ctx.show(
        "System timers",
        &CommandSpec::new("systemctl", &["list-timers", "--all", "--no-pager"]),
    );
    ctx.show(
        "User timers",
        &CommandSpec::new(
            "systemctl",
            &["--user", "list-timers", "--all", "--no-pager"],
        ),
    );
    ctx.heading("/etc/cron.d");
    for entry in fs::read_dir("/etc/cron.d").into_iter().flatten().flatten() {
        ctx.line(&entry.file_name().to_string_lossy());
    }
    Ok(())
}
