//! Linux: `hostnamectl`, `lscpu`, `lsblk`, `ip`, `nmcli`, `systemctl`, the package
//! database of whichever manager is present, `crontab`, `/sys` and `/etc`. Nothing here
//! refreshes a package index.

use std::fs;
use std::path::Path;

use crate::ctx::Ctx;
use crate::ctx::Secret;
use crate::ctx::Step::{Cmd, Note};
use crate::error::SectionResult;
use crate::exec::CommandSpec;
use crate::model::AdminNeed::{No, Partial};
use crate::sources::UserDirs;

use super::Imp::{self, Code, Steps};
use super::{common, unix};

pub(super) fn lookup(id: &str) -> Option<Imp> {
    Some(match id {
        "system_info" => Code(system_info, No),
        "cpu" => Steps(&[Cmd("", "lscpu", &[])], No),
        "memory" => Steps(
            &[Cmd("Usage", "free", &["-h"]), Cmd("Modules", "lsmem", &[])],
            No,
        ),
        "board_firmware" => Code(board_firmware, No),
        "gpu" => Code(gpu, No),
        "security_chip" => Code(security_chip, Partial),
        "monitors" | "display_settings" => Code(displays, No),
        "disks" => Steps(
            &[
                Cmd(
                    "Block devices",
                    "lsblk",
                    &["-o", "NAME,SIZE,TYPE,FSTYPE,LABEL,MOUNTPOINT,MODEL"],
                ),
                Cmd("Space", "df", &["-hT"]),
                Cmd("Mounts", "findmnt", &["--real"]),
            ],
            No,
        ),
        "disk_health" => Code(disk_health, Partial),
        "encryption" => Code(encryption, Partial),
        "network_adapters" => Steps(
            &[
                Cmd("Links", "ip", &["-br", "link"]),
                Cmd("Addresses", "ip", &["-br", "addr"]),
            ],
            No,
        ),
        "network_profiles" => Steps(
            &[
                Cmd("Connections", "nmcli", &["connection", "show"]),
                Cmd("Devices", "nmcli", &["device", "status"]),
                Cmd("systemd-networkd", "networkctl", &["list"]),
            ],
            No,
        ),
        "dns" => Code(dns, No),
        "proxy" => Code(proxy, No),
        "vpn" => Code(vpn, No),
        "routes" => Steps(
            &[
                Cmd("IPv4", "ip", &["route"]),
                Cmd("IPv6", "ip", &["-6", "route"]),
            ],
            No,
        ),
        "listening_ports" => Code(common::listening_ports, No),
        "ssh_server" => Code(ssh_server, No),
        "wifi" => Code(wifi, Partial),
        "hosts_file" => Code(common::hosts_file, No),
        "firewall" => Code(firewall, Partial),
        "shares" => Code(shares, No),
        "devices" => Steps(&[Cmd("PCI", "lspci", &["-nn"])], No),
        "device_errors" => Steps(
            &[Cmd(
                "Kernel errors this boot",
                "journalctl",
                &["-k", "-p", "err", "-b", "--no-pager", "-n", "200"],
            )],
            Partial,
        ),
        "usb" => Steps(&[Cmd("", "lsusb", &[])], No),
        "bluetooth" => Steps(
            &[
                Cmd("Devices", "bluetoothctl", &["devices"]),
                Cmd("Radios", "rfkill", &["list"]),
            ],
            No,
        ),
        "audio" => Steps(
            &[
                Cmd("Outputs", "pactl", &["list", "short", "sinks"]),
                Cmd("Inputs", "pactl", &["list", "short", "sources"]),
                Cmd("Cards", "aplay", &["-l"]),
            ],
            No,
        ),
        "drivers" => Steps(
            &[
                Cmd("Loaded kernel modules", "lsmod", &[]),
                Cmd("DKMS modules", "dkms", &["status"]),
            ],
            No,
        ),
        "printers" => Steps(&[Cmd("", "lpstat", &["-p", "-d", "-v"])], No),
        "power_plans" => Steps(
            &[
                Cmd("Power profile", "powerprofilesctl", &["list"]),
                Cmd("Power sources", "upower", &["-d"]),
                Cmd(
                    "Sleep and lid settings",
                    "cat",
                    &["/etc/systemd/logind.conf"],
                ),
            ],
            No,
        ),
        "battery" => Code(battery, No),
        "services" => Steps(
            &[
                Cmd(
                    "System services",
                    "systemctl",
                    &["list-units", "--type=service", "--all", "--no-pager"],
                ),
                Cmd(
                    "Enabled at boot",
                    "systemctl",
                    &["list-unit-files", "--state=enabled", "--no-pager"],
                ),
                Cmd(
                    "Enabled for this user",
                    "systemctl",
                    &["--user", "list-unit-files", "--state=enabled", "--no-pager"],
                ),
            ],
            No,
        ),
        "processes" => Code(common::processes, No),
        "current_user" => Steps(
            &[
                Cmd("id", "id", &[]),
                Cmd("Sessions", "loginctl", &["list-sessions", "--no-pager"]),
            ],
            No,
        ),
        "local_users" => Code(local_users, No),
        "local_groups" => Code(local_groups, No),
        "installed_programs" => Code(installed_programs, No),
        "store_apps" => Steps(
            &[
                Cmd(
                    "Flatpak",
                    "flatpak",
                    &["list", "--columns=application,version,origin"],
                ),
                Cmd("Snap", "snap", &["list"]),
            ],
            No,
        ),
        "package_managers" => Code(package_managers, No),
        "git" => Code(common::git, No),
        "go" => Code(common::go, No),
        "rust" => Code(common::rust, No),
        "cpp_toolchain" => Code(common::cpp_toolchain, No),
        "dotnet" => Code(common::dotnet, No),
        "node" => Code(common::node, No),
        "python" => Code(common::python, No),
        "vscode" => Code(common::vscode, No),
        "docker" => Code(common::docker, No),
        "ssh_keys" => Code(common::ssh_keys, No),
        "config_backup" => Code(common::config_backup, No),
        "browsers_chromium" => Code(common::chromium, No),
        "browsers_firefox" => Code(common::firefox, No),
        "language_region" => Steps(
            &[
                Cmd("Locale and keyboard", "localectl", &["status"]),
                Cmd("Time", "timedatectl", &[]),
                Cmd("Locale variables", "locale", &[]),
            ],
            No,
        ),
        "keyboard" => Steps(
            &[
                Cmd("X keyboard", "setxkbmap", &["-query"]),
                Cmd(
                    "GNOME input sources",
                    "gsettings",
                    &["get", "org.gnome.desktop.input-sources", "sources"],
                ),
                Cmd(
                    "GNOME switching options",
                    "gsettings",
                    &["get", "org.gnome.desktop.input-sources", "xkb-options"],
                ),
            ],
            No,
        ),
        "desktop_settings" => Code(desktop_settings, No),
        "user_folders" => Code(unix::user_folders, No),
        "default_apps" => Code(default_apps, No),
        "certificates" => Code(certificates, No),
        "updates" => Code(updates, No),
        "security_status" => Steps(
            &[
                Cmd("SELinux", "getenforce", &[]),
                Cmd("SELinux details", "sestatus", &[]),
                Cmd("AppArmor", "aa-status", &[]),
                Note("AppArmor and some firewall listings need root"),
            ],
            Partial,
        ),
        "shell_environment" => Code(unix::shell_environment, No),
        "event_log" => Steps(
            &[
                Cmd(
                    "Errors in the last 7 days",
                    "journalctl",
                    &["-p", "err", "-S", "-7days", "--no-pager", "-n", "150"],
                ),
                Cmd("Restarts and shutdowns", "last", &["-x", "-n", "30"]),
            ],
            Partial,
        ),
        "fonts" => Code(common::fonts, No),
        "startup_programs" => Code(common::startup_programs, No),
        "environment_variables" => Code(common::environment_variables, No),
        "path_entries" => Code(common::path_entries, No),
        "scheduled_tasks" => Code(scheduled_tasks, No),
        "user_folder_sizes" => Code(common::user_folder_sizes, No),
        "easy_to_lose_data" => Code(common::easy_to_lose_data, No),
        _ => return None,
    })
}

fn system_info(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show("Host", &CommandSpec::new("hostnamectl", &[] as &[&str]));
    ctx.show("Kernel", &CommandSpec::new("uname", &["-a"]));
    unix::show_file(ctx, "/etc/os-release", "/etc/os-release");
    ctx.show("Uptime", &CommandSpec::new("uptime", &["-p"]));
    Ok(())
}

/// The desktop-management table of the firmware, without serial numbers.
fn board_firmware(ctx: &mut Ctx<'_>) -> SectionResult {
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

fn gpu(ctx: &mut Ctx<'_>) -> SectionResult {
    unix::show_matching(
        ctx,
        "Graphics controllers",
        "lspci",
        &["-nn"],
        &["vga", "3d", "display"],
    );
    Ok(())
}

fn security_chip(ctx: &mut Ctx<'_>) -> SectionResult {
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

fn displays(ctx: &mut Ctx<'_>) -> SectionResult {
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

fn disk_health(ctx: &mut Ctx<'_>) -> SectionResult {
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

fn encryption(ctx: &mut Ctx<'_>) -> SectionResult {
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

fn dns(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show(
        "resolvectl",
        &CommandSpec::new("resolvectl", &["status", "--no-pager"]),
    );
    unix::show_file(ctx, "/etc/resolv.conf", "/etc/resolv.conf");
    Ok(())
}

/// Proxy variables may carry `user:password@`: the report text is scrubbed on the way in.
fn proxy(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.heading("Environment");
    ctx.ok_step();
    for name in [
        "http_proxy",
        "https_proxy",
        "ftp_proxy",
        "all_proxy",
        "no_proxy",
    ] {
        for variant in [name.to_string(), name.to_uppercase()] {
            if let Ok(value) = std::env::var(&variant) {
                ctx.line(&format!("{variant}={value}"));
            }
        }
    }
    ctx.show(
        "GNOME",
        &CommandSpec::new("gsettings", &["get", "org.gnome.system.proxy", "mode"]),
    );
    Ok(())
}

fn vpn(ctx: &mut Ctx<'_>) -> SectionResult {
    unix::show_matching(
        ctx,
        "VPN connections",
        "nmcli",
        &["-t", "-f", "NAME,TYPE", "connection", "show"],
        &["vpn", "wireguard"],
    );
    ctx.show(
        "WireGuard",
        &CommandSpec::new("wg", &["show", "interfaces"]),
    );
    Ok(())
}

fn ssh_server(ctx: &mut Ctx<'_>) -> SectionResult {
    for unit in ["ssh", "sshd"] {
        ctx.show(unit, &CommandSpec::new("systemctl", &["is-enabled", unit]));
    }
    ctx.heading("Backup (host keys are not copied)");
    unix::copy_if_present(ctx, "openssh", Path::new("/etc/ssh/sshd_config"));
    Ok(())
}

fn wifi(ctx: &mut Ctx<'_>) -> SectionResult {
    let listing = ctx
        .cmd_data("nmcli", &["-t", "-f", "NAME,TYPE", "connection", "show"])
        .unwrap_or_default();
    let names: Vec<String> = listing
        .lines()
        .filter_map(|line| line.rsplit_once(':'))
        .filter(|(_, kind)| kind.contains("wireless"))
        .map(|(name, _)| name.replace("\\:", ":"))
        .collect();
    ctx.heading("Saved Wi-Fi networks");
    if names.is_empty() {
        ctx.note("none, or NetworkManager is not in use");
        return Ok(());
    }
    for name in &names {
        ctx.line(name);
    }
    if !ctx.wants_secrets() {
        ctx.note("passwords were not read: secrets are not included in this run");
        return Ok(());
    }
    let mut table = String::from("Wi-Fi networks and their passwords\n\n");
    for name in &names {
        ctx.check()?;
        let output = ctx.run(&CommandSpec::new(
            "nmcli",
            &[
                "-s",
                "-g",
                "802-11-wireless-security.psk",
                "connection",
                "show",
                name,
            ],
        ));
        let password = output.stdout.trim();
        table.push_str(&format!(
            "{name}\t{}\n",
            if password.is_empty() {
                "(none, or not readable without root)"
            } else {
                password
            }
        ));
    }
    ctx.secret_file(
        "wifi/passwords.txt",
        "the Wi-Fi passwords",
        &Secret::new(table),
    );
    Ok(())
}

fn firewall(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show(
        "firewalld",
        &CommandSpec::new("firewall-cmd", &["--list-all"]),
    );
    if ctx.elevated() {
        ctx.show("ufw", &CommandSpec::new("ufw", &["status", "verbose"]));
        ctx.show("nftables", &CommandSpec::new("nft", &["list", "ruleset"]));
        ctx.show("iptables", &CommandSpec::new("iptables", &["-S"]));
    } else {
        ctx.note("ufw, nftables and iptables rules need root and were not read");
    }
    Ok(())
}

fn shares(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show(
        "Network mounts",
        &CommandSpec::new("findmnt", &["-t", "nfs,nfs4,cifs,smb3,fuse.sshfs"]),
    );
    unix::copy_if_present(ctx, "network", Path::new("/etc/samba/smb.conf"));
    unix::copy_if_present(ctx, "network", Path::new("/etc/exports"));
    Ok(())
}

fn battery(ctx: &mut Ctx<'_>) -> SectionResult {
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

fn local_users(ctx: &mut Ctx<'_>) -> SectionResult {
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

fn local_groups(ctx: &mut Ctx<'_>) -> SectionResult {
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
fn installed_programs(ctx: &mut Ctx<'_>) -> SectionResult {
    let candidates: [(&str, &[&str]); 4] = [
        (
            "dpkg-query",
            &["-W", "-f=${Package},${Version},${Architecture}\n"],
        ),
        (
            "rpm",
            &["-qa", "--qf", "%{NAME},%{VERSION}-%{RELEASE},%{ARCH}\n"],
        ),
        ("pacman", &["-Q"]),
        ("apk", &["info", "-v"]),
    ];
    for (program, args) in candidates {
        if !ctx.has_tool(program) {
            continue;
        }
        if let Some(list) = ctx.cmd_data(program, args) {
            let count = list.lines().count();
            ctx.line(&format!("{count} packages from {program}"));
            ctx.write_data_file("packages", "installed_packages.csv", &list);
            ctx.line(list.trim_end());
            return Ok(());
        }
    }
    ctx.note("no supported package database was found (dpkg, rpm, pacman, apk)");
    Ok(())
}

fn package_managers(ctx: &mut Ctx<'_>) -> SectionResult {
    if ctx.has_tool("apt-mark") {
        if let Some(manual) = ctx.cmd_data("apt-mark", &["showmanual"]) {
            ctx.heading("apt: installed on request");
            ctx.line(&format!("{} packages", manual.lines().count()));
            ctx.write_data_file("packages", "apt-manual.txt", &manual);
            ctx.note("restore with: xargs -a apt-manual.txt sudo apt install");
        }
        ctx.show("apt: held", &CommandSpec::new("apt-mark", &["showhold"]));
        unix::copy_if_present(ctx, "packages", Path::new("/etc/apt/sources.list"));
        for entry in fs::read_dir("/etc/apt/sources.list.d")
            .into_iter()
            .flatten()
            .flatten()
        {
            let name = format!("apt-{}", entry.file_name().to_string_lossy());
            ctx.copy_config("packages", &entry.path(), &name);
        }
    }
    if ctx.has_tool("pacman")
        && let Some(explicit) = ctx.cmd_data("pacman", &["-Qqe"])
    {
        ctx.write_data_file("packages", "pacman-explicit.txt", &explicit);
    }
    if ctx.has_tool("flatpak")
        && let Some(apps) = ctx.cmd_data("flatpak", &["list", "--app", "--columns=application"])
    {
        ctx.write_data_file("packages", "flatpak-apps.txt", &apps);
        ctx.note("restore with: xargs -a flatpak-apps.txt flatpak install");
    }
    if ctx.has_tool("snap") {
        ctx.show("snap", &CommandSpec::new("snap", &["list"]));
    }
    if ctx.has_tool("brew") {
        ctx.show("Homebrew", &CommandSpec::new("brew", &["leaves"]));
    }
    Ok(())
}

fn desktop_settings(ctx: &mut Ctx<'_>) -> SectionResult {
    for (label, schema, key) in [
        ("GTK theme", "org.gnome.desktop.interface", "gtk-theme"),
        ("Icon theme", "org.gnome.desktop.interface", "icon-theme"),
        (
            "Colour scheme",
            "org.gnome.desktop.interface",
            "color-scheme",
        ),
        ("Interface font", "org.gnome.desktop.interface", "font-name"),
        ("Wallpaper", "org.gnome.desktop.background", "picture-uri"),
        ("Pinned apps", "org.gnome.shell", "favorite-apps"),
    ] {
        ctx.show(label, &CommandSpec::new("gsettings", &["get", schema, key]));
    }
    if let Some(dump) = ctx.cmd_data("dconf", &["dump", "/"]) {
        if let Some(path) = ctx.backup_path("desktop", "dconf-settings.ini") {
            let _ = fs::write(&path, dump);
            if let Some(directory) = path.parent().map(Path::to_path_buf) {
                ctx.triage_dir(&directory, "desktop");
            }
        }
        ctx.note("restore with: dconf load / < dconf-settings.ini");
    }
    Ok(())
}

fn default_apps(ctx: &mut Ctx<'_>) -> SectionResult {
    for mime in [
        "text/html",
        "x-scheme-handler/http",
        "x-scheme-handler/mailto",
        "application/pdf",
        "text/plain",
        "inode/directory",
        "image/png",
        "video/mp4",
    ] {
        ctx.check()?;
        if let Some(app) = ctx.cmd_data("xdg-mime", &["query", "default", mime]) {
            ctx.line(&format!("{mime}: {}", app.trim()));
        }
    }
    if let Some(dirs) = UserDirs::current(ctx.os()) {
        unix::copy_if_present(
            ctx,
            "default_apps",
            &dirs.roaming_data.join("mimeapps.list"),
        );
    }
    Ok(())
}

fn certificates(ctx: &mut Ctx<'_>) -> SectionResult {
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

fn updates(ctx: &mut Ctx<'_>) -> SectionResult {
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

fn scheduled_tasks(ctx: &mut Ctx<'_>) -> SectionResult {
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
