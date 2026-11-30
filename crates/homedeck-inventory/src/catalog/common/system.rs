//! Sections read through `homedeck-system` rather than a command, the same on every OS.

use homedeck_system::{PortInfo, Protocol};

use crate::ctx::Ctx;
use crate::error::{SectionError, SectionResult};

pub(crate) fn processes(ctx: &mut Ctx<'_>) -> SectionResult {
    let mut list = homedeck_system::list_processes()
        .map_err(|error| SectionError::failed(format!("cannot list processes: {error}")))?;
    ctx.ok_step();
    list.sort_by_key(|process| std::cmp::Reverse(process.cpu_time_ms.unwrap_or(0)));
    ctx.line(&format!(
        "{} processes, most CPU time first (a snapshot at the time of the report)",
        list.len()
    ));
    ctx.line(&format!(
        "{:>7} {:>7} {:>12} {:>12}  Name",
        "PID", "Parent", "CPU ms", "Memory"
    ));
    for process in list.iter().take(400) {
        ctx.line(&format!(
            "{:>7} {:>7} {:>12} {:>12}  {}",
            process.pid,
            process
                .parent_pid
                .map_or("-".to_string(), |p| p.to_string()),
            process
                .cpu_time_ms
                .map_or("-".to_string(), |v| v.to_string()),
            process
                .memory_bytes
                .map_or("-".to_string(), |v| v.to_string()),
            process.name
        ));
    }
    Ok(())
}

pub(crate) fn listening_ports(ctx: &mut Ctx<'_>) -> SectionResult {
    let ports = homedeck_system::list_ports()
        .map_err(|error| SectionError::failed(format!("cannot list ports: {error}")))?;
    ctx.ok_step();
    ctx.heading("TCP, listening");
    for port in ports.iter().filter(|p| {
        p.protocol == Protocol::Tcp
            && p.state.as_deref().is_some_and(|s| {
                s.eq_ignore_ascii_case("listen") || s.eq_ignore_ascii_case("listening")
            })
    }) {
        ctx.line(&port_line(port));
    }
    ctx.heading("UDP");
    for port in ports.iter().filter(|p| p.protocol == Protocol::Udp) {
        ctx.line(&port_line(port));
    }
    Ok(())
}

fn port_line(port: &PortInfo) -> String {
    format!(
        "{:>6}  {:<40} pid {:<7} {}",
        port.local_port,
        port.local_address,
        port.pid.map_or("-".to_string(), |p| p.to_string()),
        port.process_name.as_deref().unwrap_or("")
    )
}

pub(crate) fn startup_programs(ctx: &mut Ctx<'_>) -> SectionResult {
    let entries = homedeck_system::list_autostart()
        .map_err(|error| SectionError::failed(format!("cannot list startup entries: {error}")))?;
    ctx.ok_step();
    if entries.is_empty() {
        ctx.note("no startup entries found");
    }
    for entry in entries {
        // The command is as configured and may hold a credential: `line` redacts it.
        ctx.line(&format!(
            "{} [{} / {}] enabled: {}\n    {}\n    {}",
            entry.name,
            entry.source,
            entry.scope,
            entry
                .enabled
                .map_or("unknown", |enabled| if enabled { "yes" } else { "no" }),
            entry.command,
            entry.location
        ));
    }
    Ok(())
}
