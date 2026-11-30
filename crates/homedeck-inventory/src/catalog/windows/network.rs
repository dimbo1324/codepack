use std::path::PathBuf;

use crate::ctx::Ctx;
use crate::ctx::Step::{Cmd, Ps};
use crate::error::SectionResult;
use crate::exec::CommandSpec;
use crate::model::AdminNeed::{No, Partial};

use super::super::Imp::{self, Code, Steps};
use super::wifi;

pub(super) fn lookup(id: &str) -> Option<Imp> {
    Some(match id {
        "network_adapters" => Steps(
            &[
                Ps("Adapters", "Get-NetAdapter | Format-List"),
                Ps("Addresses", "Get-NetIPAddress | Format-List"),
            ],
            No,
        ),
        "network_profiles" => Steps(
            &[Ps(
                "Public / private profiles",
                "Get-NetConnectionProfile | Format-Table -AutoSize",
            )],
            No,
        ),
        "dns" => Steps(
            &[
                Ps(
                    "Servers",
                    "Get-DnsClientServerAddress | Where-Object { $_.ServerAddresses } | Format-Table InterfaceAlias, AddressFamily, ServerAddresses -AutoSize",
                ),
                Ps(
                    "Client",
                    "Get-DnsClient | Format-Table InterfaceAlias, ConnectionSpecificSuffix, RegisterThisConnectionsAddress -AutoSize",
                ),
                Ps(
                    "DNS over HTTPS servers",
                    "if (Get-Command Get-DnsClientDohServerAddress -ErrorAction SilentlyContinue) { Get-DnsClientDohServerAddress | Format-Table -AutoSize }",
                ),
            ],
            No,
        ),
        "proxy" => Steps(
            &[
                Cmd("System (WinHTTP)", "netsh", &["winhttp", "show", "proxy"]),
                Ps(
                    "User (WinINet)",
                    r"Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Internet Settings' | Select-Object ProxyEnable, ProxyServer, ProxyOverride, AutoConfigURL, AutoDetect | Format-List",
                ),
            ],
            No,
        ),
        "vpn" => Code(vpn, No),
        "routes" => Steps(
            &[
                Cmd("route print", "route", &["print"]),
                Ps(
                    "Persistent routes added by hand",
                    "Get-NetRoute -PolicyStore PersistentStore | Format-Table -AutoSize",
                ),
            ],
            No,
        ),
        "remote_desktop" => Code(remote_desktop, No),
        "ssh_server" => Code(ssh_server, No),
        "wifi" => Code(wifi::wifi, Partial),
        "firewall" => Code(firewall, Partial),
        "shares" => Steps(
            &[
                Ps("Shared folders", "Get-SmbShare | Format-Table -AutoSize"),
                Ps(
                    "Drives",
                    "Get-PSDrive -PSProvider FileSystem | Format-Table -AutoSize",
                ),
                Cmd("net use", "net", &["use"]),
            ],
            Partial,
        ),
        _ => return None,
    })
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

fn vpn(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ps(
        "Connections of this user",
        "Get-VpnConnection | Format-List",
    );
    ctx.ps(
        "Connections for all users",
        "Get-VpnConnection -AllUserConnection | Format-List",
    );
    ctx.heading("Backup of the RAS phone books (no passwords)");
    if let Some(roaming) = env_path("APPDATA") {
        let file = roaming
            .join("Microsoft")
            .join("Network")
            .join("Connections")
            .join("Pbk")
            .join("rasphone.pbk");
        ctx.copy_config("vpn", &file, "rasphone_user.pbk");
    }
    if let Some(data) = env_path("ProgramData") {
        let file = data
            .join("Microsoft")
            .join("Network")
            .join("Connections")
            .join("Pbk")
            .join("rasphone.pbk");
        ctx.copy_config("vpn", &file, "rasphone_allusers.pbk");
    }
    ctx.note("restore by putting the file back in the same folder");
    Ok(())
}

fn remote_desktop(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ps(
        "Saved servers",
        r"$k = 'HKCU:\Software\Microsoft\Terminal Server Client\Servers'
if (Test-Path $k) { Get-ChildItem $k | ForEach-Object { [pscustomobject]@{ Server = $_.PSChildName; UsernameHint = (Get-ItemProperty $_.PSPath).UsernameHint } } | Format-Table -AutoSize } else { 'No saved Remote Desktop servers.' }",
    );
    ctx.heading(".rdp files in Documents and on the Desktop");
    let Some(home) = env_path("USERPROFILE") else {
        return Ok(());
    };
    for folder in [home.join("Documents"), home.join("Desktop")] {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("rdp"))
            {
                let name = entry.file_name().to_string_lossy().into_owned();
                ctx.copy_config("rdp", &path, &name);
            }
        }
    }
    Ok(())
}

fn ssh_server(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ps(
        "OpenSSH Server service",
        "$s = Get-Service sshd -ErrorAction SilentlyContinue; if ($s) { $s | Format-List Name, Status, StartType } else { 'OpenSSH Server is not installed.' }",
    );
    if let Some(data) = env_path("ProgramData") {
        let ssh = data.join("ssh");
        ctx.heading("Backup (the server's host keys are not copied)");
        ctx.copy_file_to("openssh", &ssh.join("sshd_config"), None);
        ctx.copy_file_to("openssh", &ssh.join("administrators_authorized_keys"), None);
    }
    Ok(())
}

fn firewall(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ps(
        "Rules added by users or programs (not the built-in groups)",
        r#"Get-NetFirewallRule | Where-Object { -not $_.Group -and $_.DisplayName -notlike 'Core Networking*' } | Select-Object DisplayName, Direction, Action, Enabled, Profile | Format-Table -AutoSize"#,
    );
    if let Some(file) = ctx.backup_path("network", "firewall.wfw") {
        let output = ctx.run(&CommandSpec::new(
            "netsh",
            &["advfirewall", "export", &file.display().to_string()],
        ));
        let made = ctx.expect_file(&file, "firewall export");
        ctx.heading("Full export");
        ctx.line(if output.usable() && made {
            "saved: firewall.wfw (restore with: netsh advfirewall import <file>)"
        } else {
            "could not be created (administrator rights are needed)"
        });
    }
    Ok(())
}
