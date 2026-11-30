//! One run: pick the sections, make the result folder, run each section under its own
//! time budget and failure boundary, and write the files that describe the run.

mod destination;
mod docs;
mod write;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use homedeck_core::CancellationToken;
use homedeck_core::time::UtcDateTime;

use crate::catalog::{self, SectionDef};
use crate::ctx::{Ctx, Env, Harvest};
use crate::error::{InventoryError, Result, SectionError};
use crate::exec::{CommandRunner, SystemRunner};
use crate::layout::Layout;
use crate::model::{
    AdminNeed, InventoryProgress, InventoryReport, Phase, SCHEMA_VERSION, SectionRecord, Status,
    StatusCounts,
};
use crate::options::InventoryOptions;
use crate::os::Os;
use crate::safety::host_name;
use crate::sources::UserDirs;

/// Runs the inventory on this machine and writes the result folder.
///
/// Blocks until every section has run or `cancel` is set. Progress is reported through
/// `on_progress`; it carries section names and states, never command output.
pub fn run(
    options: &InventoryOptions,
    cancel: &CancellationToken,
    on_progress: &dyn Fn(InventoryProgress),
) -> Result<InventoryReport> {
    let os = Os::current();
    let setup = Setup {
        os,
        elevated: homedeck_system::is_elevated(),
        runner: &SystemRunner,
        defs: catalog::for_os(os),
        dirs: UserDirs::current(os),
    };
    run_with(&setup, options, cancel, on_progress)
}

/// Everything a run takes from outside, so a test can replace any of it.
pub(crate) struct Setup<'a> {
    pub os: Os,
    pub elevated: bool,
    pub runner: &'a dyn CommandRunner,
    pub defs: Vec<SectionDef>,
    pub dirs: Option<UserDirs>,
}

pub(crate) fn run_with(
    setup: &Setup<'_>,
    options: &InventoryOptions,
    cancel: &CancellationToken,
    on_progress: &dyn Fn(InventoryProgress),
) -> Result<InventoryReport> {
    let selected = select(&setup.defs, &options.sections)?;
    if !setup.elevated && !options.continue_without_admin {
        return Err(InventoryError::AdministratorDeclined);
    }
    let parent = destination::parent_for(options.destination.as_deref(), setup.dirs.as_ref())?;
    let started = UtcDateTime::now();
    let started_at_unix = homedeck_core::time::unix_timestamp_now();
    let host = host_name();
    let folder =
        destination::create_result_folder(&parent, &destination::folder_name(&host, &started))?;
    let layout = Layout::new(folder);
    write::make_dir(&layout.sections())?;

    let env = Env {
        os: setup.os,
        elevated: setup.elevated,
        runner: setup.runner,
        layout: &layout,
        options,
    };

    let clock = Instant::now();
    let total = selected.len();
    let mut finished: Vec<write::Finished> = Vec::with_capacity(total);
    for (position, def) in selected.iter().enumerate() {
        let index = position + 1;
        let progress = |phase, status| {
            on_progress(InventoryProgress {
                index,
                total,
                id: def.id.to_string(),
                title: def.title.to_string(),
                phase,
                status,
            });
        };
        if cancel.is_cancelled() {
            finished.push(not_run(
                def,
                index,
                Status::Cancelled,
                "the run was cancelled before this section started",
            ));
            continue;
        }
        progress(Phase::Started, None);
        let outcome = execute(def, index, &env, cancel);
        progress(Phase::Finished, Some(outcome.record.status));
        finished.push(outcome);
    }
    let cancelled = cancel.is_cancelled();

    let finished_at = UtcDateTime::now();
    let records: Vec<SectionRecord> = finished.iter().map(|f| f.record.clone()).collect();
    let mut report = InventoryReport {
        schema_version: SCHEMA_VERSION,
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
        host,
        os: setup.os,
        arch: std::env::consts::ARCH.to_string(),
        elevated: setup.elevated,
        include_secrets: options.include_secrets,
        folder: layout.root().display().to_string(),
        started_at: started.format_iso8601_utc(),
        started_at_unix,
        finished_at: finished_at.format_iso8601_utc(),
        finished_at_unix: homedeck_core::time::unix_timestamp_now(),
        duration_ms: u64::try_from(clock.elapsed().as_millis()).unwrap_or(u64::MAX),
        cancelled,
        counts: StatusCounts::of(&records),
        total_bytes: 0,
        sections: records,
    };
    write::write_all(&layout, &mut report, &finished, options)?;
    Ok(report)
}

fn select(defs: &[SectionDef], wanted: &[String]) -> Result<Vec<SectionDef>> {
    if wanted.is_empty() {
        return Ok(defs.to_vec());
    }
    for id in wanted {
        if !defs.iter().any(|def| def.id == id) {
            return Err(InventoryError::UnknownSection(id.clone()));
        }
    }
    Ok(defs
        .iter()
        .filter(|def| wanted.iter().any(|id| id == def.id))
        .copied()
        .collect())
}

fn not_run(def: &SectionDef, index: usize, status: Status, reason: &str) -> write::Finished {
    write::Finished {
        record: SectionRecord {
            index,
            id: def.id.to_string(),
            title: def.title.to_string(),
            group: def.group,
            status,
            reason: Some(reason.to_string()),
            duration_ms: 0,
            file: String::new(),
            artifacts: Vec::new(),
            secret_files: Vec::new(),
        },
        text: docs::not_run_body(status, reason),
        started_at: String::new(),
        combined: Vec::new(),
    }
}

fn execute(
    def: &SectionDef,
    index: usize,
    env: &Env<'_>,
    cancel: &CancellationToken,
) -> write::Finished {
    let Some(imp) = def.imp else {
        return not_run(def, index, Status::Unavailable, def.unavailable);
    };
    if imp.admin() == AdminNeed::Required && !env.elevated {
        return not_run(
            def,
            index,
            Status::Skipped,
            "needs administrator rights, which this run does not have",
        );
    }

    let budget = env.options.timeout_for(def.id, def.timeout);
    let started_at = UtcDateTime::now().format_iso8601_utc();
    let clock = Instant::now();
    let mut ctx = Ctx::new(env, cancel, budget);
    if imp.admin() == AdminNeed::Partial && !env.elevated {
        ctx.note("not running as administrator: the system may withhold part of this listing");
    }
    // A collector that panics fails its own section, not the run.
    let result = catch_unwind(AssertUnwindSafe(|| imp.run(&mut ctx)))
        .unwrap_or_else(|_| Err(SectionError::failed("the collector stopped unexpectedly")));
    let harvest = ctx.harvest();
    let (status, reason) = conclude(&result, &harvest, cancel, budget);
    let layout = env.layout;
    finished(
        SectionRecord {
            index,
            id: def.id.to_string(),
            title: def.title.to_string(),
            group: def.group,
            status,
            reason,
            duration_ms: u64::try_from(clock.elapsed().as_millis()).unwrap_or(u64::MAX),
            file: String::new(),
            artifacts: unique_relative(layout, &harvest.artifacts),
            secret_files: unique_relative(layout, &harvest.secret_files),
        },
        started_at,
        harvest,
    )
}

fn finished(record: SectionRecord, started_at: String, harvest: Harvest) -> write::Finished {
    write::Finished {
        record,
        text: harvest.text,
        started_at,
        combined: harvest.combined,
    }
}

fn unique_relative(layout: &Layout, paths: &[PathBuf]) -> Vec<String> {
    let mut names: Vec<String> = paths.iter().map(|path| layout.relative(path)).collect();
    names.sort();
    names.dedup();
    names
}

fn conclude(
    result: &std::result::Result<(), SectionError>,
    harvest: &Harvest,
    cancel: &CancellationToken,
    budget: Duration,
) -> (Status, Option<String>) {
    match result {
        Err(SectionError::Cancelled) => (Status::Cancelled, Some("cancelled".to_string())),
        Err(SectionError::TimedOut) => (
            Status::TimedOut,
            Some(format!(
                "used its time budget of {} s; what was collected is kept",
                budget.as_secs()
            )),
        ),
        Err(SectionError::Failed(reason)) => (Status::Failed, Some(reason.clone())),
        Ok(()) if cancel.is_cancelled() => (Status::Cancelled, Some("cancelled".to_string())),
        Ok(()) if harvest.problems.is_empty() => (Status::Ok, None),
        Ok(()) => {
            let shown: Vec<&str> = harvest
                .problems
                .iter()
                .take(3)
                .map(String::as_str)
                .collect();
            let mut reason = shown.join("; ");
            if harvest.problems.len() > shown.len() {
                reason.push_str(&format!(
                    "; and {} more",
                    harvest.problems.len() - shown.len()
                ));
            }
            let status = if harvest.ok_steps > 0 {
                Status::Partial
            } else if harvest.problems.iter().all(|p| p.ends_with(": timed out")) {
                Status::TimedOut
            } else {
                Status::Failed
            };
            (status, Some(reason))
        }
    }
}

#[cfg(test)]
mod tests;
