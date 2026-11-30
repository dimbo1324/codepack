//! The sections: what each one is, and per OS how it is collected.
//!
//! [`META`] is the one list of sections, in the order they run. Each OS answers
//! `lookup(id)` with how it collects a section, or `None` when it has no honest
//! equivalent; that is recorded as "not available", never faked.

mod common;
mod linux;
mod macos;
mod meta;
mod unix;
mod windows;

use std::time::Duration;

use crate::ctx::{Ctx, Step};
use crate::error::SectionResult;
use crate::model::{AdminNeed, Group};
use crate::os::Os;

pub(crate) use meta::META;

pub(crate) type Run = fn(&mut Ctx<'_>) -> SectionResult;

/// How one OS collects one section.
#[derive(Clone, Copy)]
pub(crate) enum Imp {
    Steps(&'static [Step], AdminNeed),
    Code(Run, AdminNeed),
}

impl Imp {
    pub(crate) fn admin(self) -> AdminNeed {
        match self {
            Self::Steps(_, need) | Self::Code(_, need) => need,
        }
    }

    pub(crate) fn run(self, ctx: &mut Ctx<'_>) -> SectionResult {
        match self {
            Self::Steps(steps, _) => ctx.steps(steps),
            Self::Code(code, _) => code(ctx),
        }
    }
}

pub(crate) struct Meta {
    pub id: &'static str,
    pub title: &'static str,
    pub group: Group,
    /// The time budget of the whole section, in seconds.
    pub timeout_secs: u64,
}

/// A section as one run sees it.
#[derive(Clone, Copy)]
pub(crate) struct SectionDef {
    pub id: &'static str,
    pub title: &'static str,
    pub group: Group,
    pub timeout: Duration,
    /// `None`: this OS has no equivalent.
    pub imp: Option<Imp>,
    pub unavailable: &'static str,
}

pub(crate) fn for_os(os: Os) -> Vec<SectionDef> {
    META.iter()
        .map(|meta| {
            let imp = match os {
                Os::Windows => windows::lookup(meta.id),
                Os::Macos => macos::lookup(meta.id),
                Os::Linux => linux::lookup(meta.id),
            };
            SectionDef {
                id: meta.id,
                title: meta.title,
                group: meta.group,
                timeout: Duration::from_secs(meta.timeout_secs),
                imp,
                unavailable: unavailable_reason(os, meta.id),
            }
        })
        .collect()
}

/// Why an OS has nothing for a section, in a sentence a reader can use.
fn unavailable_reason(os: Os, id: &str) -> &'static str {
    match (os, id) {
        (Os::Macos | Os::Linux, "activation") => {
            "Windows activation and licensing have no equivalent on this system."
        }
        (Os::Macos | Os::Linux, "remote_desktop") => {
            "The saved Remote Desktop connection list is specific to Windows."
        }
        (Os::Macos | Os::Linux, "drivers_backup") => {
            "Drivers are part of the kernel and system packages here, so there is no separate driver package to export."
        }
        (Os::Macos | Os::Linux, "energy_reports") => {
            "The Windows energy and sleep-study reports have no equivalent on this system."
        }
        (Os::Macos | Os::Linux, "office") => {
            "The Windows Office license listing has no equivalent on this system."
        }
        (Os::Macos | Os::Linux, "visual_studio") => {
            "Visual Studio is a Windows application; compilers are listed under C/C++ tools."
        }
        (Os::Macos | Os::Linux, "wsl") => "Windows Subsystem for Linux exists only on Windows.",
        (Os::Macos | Os::Linux, "registry_backup") => "There is no registry on this system.",
        (Os::Macos | Os::Linux, "system_features") => {
            "Windows optional features and capabilities have no equivalent on this system."
        }
        (Os::Macos, "device_errors") => {
            "macOS has no device-manager error list; hardware appears under devices."
        }
        (Os::Linux, "credential_manager") => {
            "There is no system credential list that can be read without opening the secrets."
        }
        _ => "This system has no equivalent for this section.",
    }
}

#[cfg(test)]
mod tests;
