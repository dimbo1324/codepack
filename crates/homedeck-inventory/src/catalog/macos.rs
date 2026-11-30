//! macOS: `system_profiler`, `sw_vers`, `diskutil`, `networksetup`, `pmset`, `launchctl`,
//! `defaults`, Homebrew's local listings. Nothing here asks the network: no
//! `softwareupdate -l`, no `brew update`.

use std::fs;
use std::path::PathBuf;

use crate::ctx::Ctx;
use crate::ctx::Step::{Cmd, Note};
use crate::error::SectionResult;
use crate::exec::CommandSpec;
use crate::model::AdminNeed::{No, Partial};
use crate::sources::UserDirs;

use super::Imp::{self, Code, Steps};
use super::{common, unix};

const SP: &str = "system_profiler";

pub(super) fn lookup(id: &str) -> Option<Imp> {
    Some(match id {
        "system_info" => Steps(
            &[
                Cmd("Version", "sw_vers", &[]),
                Cmd("Kernel", "uname", &["-a"]),
                Cmd("Software", SP, &["SPSoftwareDataType"]),
                Cmd("Last boot", "sysctl", &["kern.boottime"]),
            ],
            No,
        ),
        "cpu" => Steps(
            &[
                Cmd("Brand", "sysctl", &["-n", "machdep.cpu.brand_string"]),
                Cmd("Cores", "sysctl", &["hw.physicalcpu", "hw.logicalcpu"]),
                Cmd("Hardware", SP, &["SPHardwareDataType"]),
            ],
            No,
        ),
        "memory" => Steps(
            &[
                Cmd("Installed (bytes)", "sysctl", &["hw.memsize"]),
                Cmd("Memory modules", SP, &["SPMemoryDataType"]),
                Cmd("Usage", "vm_stat", &[]),
            ],
            No,
        ),
        "board_firmware" => Steps(
            &[
                Cmd("Model and boot ROM", SP, &["SPHardwareDataType"]),
                Cmd("Controller / security chip", SP, &["SPiBridgeDataType"]),
            ],
            No,
        ),
        "gpu" | "monitors" | "display_settings" => Steps(
            &[Cmd("Graphics and displays", SP, &["SPDisplaysDataType"])],
            No,
        ),
        "security_chip" => Steps(
            &[
                Cmd("System Integrity Protection", "csrutil", &["status"]),
                Cmd("Security chip", SP, &["SPiBridgeDataType"]),
            ],
            No,
        ),
        "disks" => Steps(
            &[
                Cmd("Disks", "diskutil", &["list"]),
                Cmd("APFS containers", "diskutil", &["apfs", "list"]),
                Cmd("Space", "df", &["-h"]),
            ],
            No,
        ),
        "disk_health" => Steps(
            &[
                Cmd(
                    "Storage (includes the SMART status)",
                    SP,
                    &["SPStorageDataType"],
                ),
                Cmd("NVMe", SP, &["SPNVMeDataType"]),
                Cmd("SATA", SP, &["SPSerialATADataType"]),
            ],
            No,
        ),
        "encryption" => Steps(
            &[
                Cmd("FileVault", "fdesetup", &["status"]),
                Note(
                    "a FileVault recovery key cannot be read back; it is in the Apple account or was shown when FileVault was turned on",
                ),
            ],
            No,
        ),
        "network_adapters" => Steps(
            &[
                Cmd("Hardware ports", "networksetup", &["-listallhardwareports"]),
                Cmd("Addresses", "ifconfig", &["-a"]),
            ],
            No,
        ),
        "network_profiles" => Steps(
            &[
                Cmd(
                    "Services in order",
                    "networksetup",
                    &["-listnetworkserviceorder"],
                ),
                Cmd("Locations", "networksetup", &["-listlocations"]),
            ],
            No,
        ),
        "dns" => Steps(&[Cmd("", "scutil", &["--dns"])], No),
        "proxy" => Steps(&[Cmd("", "scutil", &["--proxy"])], No),
        "vpn" => Steps(
            &[Cmd(
                "Network extensions and VPN services",
                "scutil",
                &["--nc", "list"],
            )],
            No,
        ),
        "routes" => Steps(&[Cmd("", "netstat", &["-rn"])], No),
        "listening_ports" => Code(common::listening_ports, No),
        "ssh_server" => Code(ssh_server, No),
        "wifi" => Code(wifi, No),
        "hosts_file" => Code(common::hosts_file, No),
        "firewall" => Steps(
            &[
                Cmd(
                    "State",
                    "/usr/libexec/ApplicationFirewall/socketfilterfw",
                    &["--getglobalstate"],
                ),
                Cmd(
                    "Stealth mode",
                    "/usr/libexec/ApplicationFirewall/socketfilterfw",
                    &["--getstealthmode"],
                ),
                Cmd(
                    "Application rules",
                    "/usr/libexec/ApplicationFirewall/socketfilterfw",
                    &["--listapps"],
                ),
            ],
            No,
        ),
        "shares" => Steps(
            &[
                Cmd("Sharing", "sharing", &["-l"]),
                Cmd("Mounts", "mount", &[]),
            ],
            Partial,
        ),
        "devices" => Steps(
            &[
                Cmd("PCI", SP, &["SPPCIDataType"]),
                Cmd("Thunderbolt", SP, &["SPThunderboltDataType"]),
            ],
            No,
        ),
        "usb" => Steps(&[Cmd("", SP, &["SPUSBDataType"])], No),
        "bluetooth" => Steps(&[Cmd("", SP, &["SPBluetoothDataType"])], No),
        "audio" => Steps(&[Cmd("", SP, &["SPAudioDataType"])], No),
        "drivers" => Steps(
            &[
                Cmd("System extensions", "systemextensionsctl", &["list"]),
                Cmd("Kernel extensions", "kextstat", &["-l"]),
            ],
            No,
        ),
        "printers" => Steps(&[Cmd("", "lpstat", &["-p", "-d", "-v"])], No),
        "power_plans" => Steps(
            &[
                Cmd("Current settings", "pmset", &["-g"]),
                Cmd("Settings per power source", "pmset", &["-g", "custom"]),
                Cmd("Schedule", "pmset", &["-g", "sched"]),
            ],
            No,
        ),
        "battery" => Steps(
            &[
                Cmd("", "pmset", &["-g", "batt"]),
                Cmd("Details", SP, &["SPPowerDataType"]),
            ],
            No,
        ),
        "services" => Code(services, No),
        "processes" => Code(common::processes, No),
        "current_user" => Code(current_user, No),
        "local_users" => Steps(
            &[Cmd("", "dscl", &[".", "-list", "/Users", "UniqueID"])],
            No,
        ),
        "local_groups" => Steps(
            &[
                Cmd(
                    "Groups",
                    "dscl",
                    &[".", "-list", "/Groups", "PrimaryGroupID"],
                ),
                Cmd(
                    "Administrators",
                    "dscl",
                    &[".", "-read", "/Groups/admin", "GroupMembership"],
                ),
            ],
            No,
        ),
        "credential_manager" => Steps(
            &[
                Cmd("Keychains (names only)", "security", &["list-keychains"]),
                Cmd("Default keychain", "security", &["default-keychain"]),
            ],
            No,
        ),
        "installed_programs" => Code(installed_programs, No),
        "store_apps" => Steps(
            &[Cmd(
                "Apps from the App Store",
                "mdfind",
                &["kMDItemAppStoreHasReceipt=1"],
            )],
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
                Cmd("Languages", "defaults", &["read", "-g", "AppleLanguages"]),
                Cmd("Locale", "defaults", &["read", "-g", "AppleLocale"]),
                Cmd("Time zone", "date", &["+%Z %z"]),
                Cmd("Time zone file", "ls", &["-l", "/etc/localtime"]),
            ],
            No,
        ),
        "keyboard" => Steps(
            &[
                Cmd(
                    "Enabled input sources",
                    "defaults",
                    &["read", "com.apple.HIToolbox", "AppleEnabledInputSources"],
                ),
                Cmd(
                    "Selected input sources",
                    "defaults",
                    &["read", "com.apple.HIToolbox", "AppleSelectedInputSources"],
                ),
            ],
            No,
        ),
        "desktop_settings" => Code(desktop_settings, No),
        "user_folders" => Code(unix::user_folders, No),
        "default_apps" => Steps(
            &[Cmd(
                "Handlers",
                "defaults",
                &[
                    "read",
                    "com.apple.LaunchServices/com.apple.launchservices.secure",
                    "LSHandlers",
                ],
            )],
            No,
        ),
        "certificates" => Code(certificates, No),
        "updates" => Steps(
            &[
                Cmd("Update history", "softwareupdate", &["--history"]),
                Note("`softwareupdate -l` asks Apple's servers, so it is not run"),
            ],
            No,
        ),
        "security_status" => Steps(
            &[
                Cmd("Gatekeeper", "spctl", &["--status"]),
                Cmd("System Integrity Protection", "csrutil", &["status"]),
                Cmd("FileVault", "fdesetup", &["status"]),
                Cmd(
                    "Application firewall",
                    "/usr/libexec/ApplicationFirewall/socketfilterfw",
                    &["--getglobalstate"],
                ),
            ],
            No,
        ),
        "shell_environment" => Code(unix::shell_environment, No),
        "group_policy" => Steps(
            &[
                Cmd(
                    "Device management enrollment",
                    "profiles",
                    &["status", "-type", "enrollment"],
                ),
                Cmd("Profiles", "profiles", &["list"]),
            ],
            Partial,
        ),
        "event_log" => Code(event_log, Partial),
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

fn ssh_server(ctx: &mut Ctx<'_>) -> SectionResult {
    unix::show_matching(
        ctx,
        "Remote Login service",
        "launchctl",
        &["list"],
        &["ssh"],
    );
    ctx.heading("Backup (host keys are not copied)");
    unix::copy_if_present(ctx, "openssh", &PathBuf::from("/etc/ssh/sshd_config"));
    Ok(())
}

fn wifi(ctx: &mut Ctx<'_>) -> SectionResult {
    let ports = ctx
        .cmd_data("networksetup", &["-listallhardwareports"])
        .unwrap_or_default();
    let mut device = None;
    let mut is_wifi = false;
    for line in ports.lines() {
        if let Some(port) = line.strip_prefix("Hardware Port:") {
            is_wifi = port.trim() == "Wi-Fi";
        } else if is_wifi && let Some(name) = line.strip_prefix("Device:") {
            device = Some(name.trim().to_string());
            break;
        }
    }
    match device {
        Some(device) => {
            ctx.show(
                "Preferred networks, in order",
                &CommandSpec::new("networksetup", &["-listpreferredwirelessnetworks", &device]),
            );
        }
        None => ctx.note("no Wi-Fi interface found"),
    }
    ctx.note("Wi-Fi passwords live in the keychain, which asks for approval for each one; they are not read");
    Ok(())
}

fn services(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show("Loaded jobs", &CommandSpec::new("launchctl", &["list"]));
    if let Some(uid) = ctx.cmd_data("id", &["-u"]) {
        let domain = format!("user/{}", uid.trim());
        ctx.show(
            "Disabled for this user",
            &CommandSpec::new("launchctl", &["print-disabled", &domain]),
        );
    }
    ctx.show(
        "Disabled system-wide",
        &CommandSpec::new("launchctl", &["print-disabled", "system"]),
    );
    Ok(())
}

fn current_user(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show("id", &CommandSpec::new("id", &[] as &[&str]));
    if let Ok(user) = std::env::var("USER") {
        let path = format!("/Users/{user}");
        ctx.show(
            "Account",
            &CommandSpec::new(
                "dscl",
                &[
                    ".",
                    "-read",
                    &path,
                    "RealName",
                    "UniqueID",
                    "UserShell",
                    "NFSHomeDirectory",
                ],
            ),
        );
    }
    ctx.show(
        "Directory binding",
        &CommandSpec::new("dsconfigad", &["-show"]),
    );
    Ok(())
}

fn installed_programs(ctx: &mut Ctx<'_>) -> SectionResult {
    let mut csv = String::from("name,location\n");
    let mut roots = vec![PathBuf::from("/Applications")];
    if let Some(dirs) = UserDirs::current(ctx.os()) {
        roots.push(dirs.home.join("Applications"));
    }
    for root in roots {
        let mut names: Vec<String> = fs::read_dir(&root)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".app"))
            .collect();
        names.sort();
        ctx.heading(&root.display().to_string());
        for name in names {
            ctx.line(&name);
            csv.push_str(&format!("\"{name}\",\"{}\"\n", root.display()));
        }
    }
    ctx.write_data_file("packages", "InstalledApplications.csv", &csv);
    ctx.show(
        "Versions (system_profiler)",
        &CommandSpec::new(SP, &["SPApplicationsDataType"]),
    );
    Ok(())
}

fn package_managers(ctx: &mut Ctx<'_>) -> SectionResult {
    if ctx.has_tool("brew") {
        ctx.show(
            "Homebrew formulae",
            &CommandSpec::new("brew", &["list", "--versions"]),
        );
        ctx.show(
            "Installed on request",
            &CommandSpec::new("brew", &["leaves"]),
        );
        ctx.show(
            "Casks",
            &CommandSpec::new("brew", &["list", "--cask", "--versions"]),
        );
        ctx.show("Taps", &CommandSpec::new("brew", &["tap"]));
        if let Some(bundle) = ctx.cmd_data("brew", &["bundle", "dump", "--file=-"]) {
            ctx.write_data_file("packages", "Brewfile", &bundle);
            ctx.note("restore with: brew bundle --file=Brewfile");
        }
    } else {
        ctx.heading("Homebrew");
        ctx.note("Homebrew is not installed");
    }
    if ctx.has_tool("port") {
        ctx.show("MacPorts", &CommandSpec::new("port", &["installed"]));
    }
    if ctx.has_tool("mas") {
        ctx.show("Mac App Store (mas)", &CommandSpec::new("mas", &["list"]));
    }
    Ok(())
}

fn desktop_settings(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show(
        "Appearance",
        &CommandSpec::new("defaults", &["read", "-g", "AppleInterfaceStyle"]),
    );
    for domain in ["com.apple.dock", "com.apple.finder"] {
        ctx.check()?;
        ctx.show(domain, &CommandSpec::new("defaults", &["read", domain]));
        if let Some(plist) = ctx.cmd_data("defaults", &["export", domain, "-"]) {
            ctx.write_backup("desktop", &format!("{domain}.plist"), plist.as_bytes());
        }
    }
    ctx.note(
        "restore with: defaults import <domain> <file>.plist, then restart the Dock and Finder",
    );
    Ok(())
}

fn certificates(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show(
        "Keychains",
        &CommandSpec::new("security", &["list-keychains"]),
    );
    if let Some(pem) = ctx.cmd_data("security", &["find-certificate", "-a", "-p"]) {
        ctx.write_backup("certificates", "keychain_certificates.pem", pem.as_bytes());
        ctx.line("public certificates of the keychains saved (no private keys)");
    }
    ctx.show(
        "Trust settings changed by the user",
        &CommandSpec::new("security", &["dump-trust-settings"]),
    );
    Ok(())
}

fn event_log(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show(
        "Faults in the last day",
        &CommandSpec::new(
            "log",
            &[
                "show",
                "--last",
                "1d",
                "--style",
                "compact",
                "--predicate",
                "messageType == fault",
            ],
        ),
    );
    for directory in [
        "~/Library/Logs/DiagnosticReports",
        "/Library/Logs/DiagnosticReports",
    ] {
        let path = match directory.strip_prefix("~/") {
            Some(rest) => match UserDirs::current(ctx.os()) {
                Some(dirs) => dirs.home.join(rest),
                None => continue,
            },
            None => PathBuf::from(directory),
        };
        ctx.heading(&format!("Crash reports: {}", path.display()));
        let mut names: Vec<String> = fs::read_dir(&path)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for name in names.iter().rev().take(60) {
            ctx.line(name);
        }
    }
    ctx.show(
        "Restarts and shutdowns",
        &CommandSpec::new("last", &["reboot", "shutdown"]),
    );
    Ok(())
}

fn scheduled_tasks(ctx: &mut Ctx<'_>) -> SectionResult {
    if let Some(table) = ctx.cmd_data("crontab", &["-l"]) {
        ctx.heading("crontab");
        ctx.line(table.trim_end());
        if let Some(path) = ctx.backup_path("scheduled_tasks", "crontab.txt") {
            let _ = fs::write(&path, table);
            if let Some(directory) = path.parent().map(std::path::Path::to_path_buf) {
                ctx.triage_dir(&directory, "scheduled_tasks");
            }
        }
    }
    if let Some(dirs) = UserDirs::current(ctx.os()) {
        let agents = dirs.home.join("Library").join("LaunchAgents");
        ctx.heading("Launch agents of this user (copied)");
        for entry in fs::read_dir(&agents).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            ctx.copy_config("scheduled_tasks", &entry.path(), &name);
        }
    }
    for folder in ["/Library/LaunchAgents", "/Library/LaunchDaemons"] {
        ctx.heading(&format!("{folder} (names)"));
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            ctx.line(&entry.file_name().to_string_lossy());
        }
    }
    Ok(())
}
