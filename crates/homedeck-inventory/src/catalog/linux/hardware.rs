//! Linux hardware: the machine, its firmware, screens, disks and battery.

use std::fs;
use std::path::Path;

use crate::ctx::Ctx;
use crate::error::SectionResult;
use crate::exec::CommandSpec;

use super::super::unix;

pub(super) fn system_info(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show("Host", &CommandSpec::new("hostnamectl", &[] as &[&str]));
    ctx.show("Kernel", &CommandSpec::new("uname", &["-a"]));
    unix::show_file(ctx, "/etc/os-release", "/etc/os-release");
    ctx.show("Uptime", &CommandSpec::new("uptime", &["-p"]));
    Ok(())
}

/// The desktop-management table of the firmware, without serial numbers.
pub(super) fn board_firmware(ctx: &mut Ctx<'_>) -> SectionResult {
    let fields = [
        "sys_vendor",
        "product_name",
        "product_version",
        "board_vendor",
        "board_name",
        "board_version",
        "bios_vendor",
        "bios_version",
        "bios_date",
        "chassis_type",
    ];
    ctx.ok_step();
    for field in fields {
        let path = format!("/sys/class/dmi/id/{field}");
        if let Ok(value) = fs::read_to_string(&path) {
            ctx.line(&format!("{field}: {}", value.trim()));
        }
    }
    Ok(())
}

pub(super) fn gpu(ctx: &mut Ctx<'_>) -> SectionResult {
    unix::show_matching(
        ctx,
        "Graphics controllers",
        "lspci",
        &["-nn"],
        &["vga", "3d", "display"],
    );
    Ok(())
}

pub(super) fn security_chip(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ok_step();
    let firmware = if Path::new("/sys/firmware/efi").exists() {
        "UEFI"
    } else {
        "Legacy BIOS"
    };
    ctx.line(&format!("Firmware type: {firmware}"));
    ctx.show("Secure Boot", &CommandSpec::new("mokutil", &["--sb-state"]));
    ctx.heading("TPM devices");
    let mut any = false;
    for entry in fs::read_dir("/sys/class/tpm")
        .into_iter()
        .flatten()
        .flatten()
    {
        any = true;
        ctx.line(&entry.file_name().to_string_lossy());
    }
    if !any {
        ctx.line("none found");
    }
    Ok(())
}

pub(super) fn displays(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.heading("Connectors (/sys/class/drm)");
    for entry in fs::read_dir("/sys/class/drm")
        .into_iter()
        .flatten()
        .flatten()
    {
        let status = fs::read_to_string(entry.path().join("status")).unwrap_or_default();
        if !status.is_empty() {
            ctx.line(&format!(
                "{}: {}",
                entry.file_name().to_string_lossy(),
                status.trim()
            ));
        }
    }
    ctx.show("xrandr", &CommandSpec::new("xrandr", &["--query"]));
    ctx.show(
        "GNOME text scaling",
        &CommandSpec::new(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "text-scaling-factor"],
        ),
    );
    Ok(())
}

pub(super) fn disk_health(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show(
        "Rotational disks and models",
        &CommandSpec::new("lsblk", &["-d", "-o", "NAME,ROTA,MODEL,SIZE"]),
    );
    if !ctx.has_tool("smartctl") {
        ctx.note("smartctl (smartmontools) is not installed, so there is no SMART status");
        return Ok(());
    }
    if !ctx.elevated() {
        ctx.note("SMART status needs root: run again as root for it");
        return Ok(());
    }
    let scan = ctx.cmd_data("smartctl", &["--scan"]).unwrap_or_default();
    for device in scan.lines().filter_map(|l| l.split_whitespace().next()) {
        ctx.check()?;
        ctx.show(device, &CommandSpec::new("smartctl", &["-H", device]));
    }
    Ok(())
}

pub(super) fn encryption(ctx: &mut Ctx<'_>) -> SectionResult {
    unix::show_matching(
        ctx,
        "LUKS and mapped volumes",
        "lsblk",
        &["-o", "NAME,FSTYPE,TYPE,MOUNTPOINT"],
        &["crypt", "luks"],
    );
    ctx.note("LUKS keys and passphrases are not readable and not touched; back up the LUKS header with cryptsetup luksHeaderBackup as root");
    Ok(())
}

pub(super) fn battery(ctx: &mut Ctx<'_>) -> SectionResult {
    let mut found = false;
    for entry in fs::read_dir("/sys/class/power_supply")
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("BAT") {
            continue;
        }
        found = true;
        ctx.heading(&name);
        for field in [
            "status",
            "capacity",
            "energy_full",
            "energy_full_design",
            "cycle_count",
            "technology",
        ] {
            if let Ok(value) = fs::read_to_string(entry.path().join(field)) {
                ctx.line(&format!("{field}: {}", value.trim()));
            }
        }
    }
    if !found {
        ctx.line("No battery detected (a desktop computer).");
    }
    Ok(())
}
