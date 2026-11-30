//! Linux: `hostnamectl`, `lscpu`, `lsblk`, `ip`, `nmcli`, `systemctl`, the package
//! database of whichever manager is present, `crontab`, `/sys` and `/etc`. Nothing here
//! refreshes a package index.

use crate::ctx::Step::{Cmd, Note};
use crate::model::AdminNeed::{No, Partial};

mod accounts;
mod hardware;
mod network;
mod software;

use super::Imp::{self, Code, Steps};
use super::{common, unix};
use accounts::{certificates, local_groups, local_users, scheduled_tasks, updates};
use hardware::{
    battery, board_firmware, disk_health, displays, encryption, gpu, security_chip, system_info,
};
use network::{dns, firewall, proxy, shares, ssh_server, vpn, wifi};
use software::{default_apps, desktop_settings, installed_programs, package_managers};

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
