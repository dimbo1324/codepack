//! Linux network: DNS, proxy, VPN, Wi-Fi, firewall and shares.

use std::path::Path;

use crate::ctx::Ctx;
use crate::ctx::Secret;
use crate::error::SectionResult;
use crate::exec::CommandSpec;

use super::super::unix;

pub(super) fn dns(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show(
        "resolvectl",
        &CommandSpec::new("resolvectl", &["status", "--no-pager"]),
    );
    unix::show_file(ctx, "/etc/resolv.conf", "/etc/resolv.conf");
    Ok(())
}

/// Proxy variables may carry `user:password@`: the report text is scrubbed on the way in.
pub(super) fn proxy(ctx: &mut Ctx<'_>) -> SectionResult {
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

pub(super) fn vpn(ctx: &mut Ctx<'_>) -> SectionResult {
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

pub(super) fn ssh_server(ctx: &mut Ctx<'_>) -> SectionResult {
    for unit in ["ssh", "sshd"] {
        ctx.show(unit, &CommandSpec::new("systemctl", &["is-enabled", unit]));
    }
    ctx.heading("Backup (host keys are not copied)");
    unix::copy_if_present(ctx, "openssh", Path::new("/etc/ssh/sshd_config"));
    Ok(())
}

pub(super) fn wifi(ctx: &mut Ctx<'_>) -> SectionResult {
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

pub(super) fn firewall(ctx: &mut Ctx<'_>) -> SectionResult {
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

pub(super) fn shares(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show(
        "Network mounts",
        &CommandSpec::new("findmnt", &["-t", "nfs,nfs4,cifs,smb3,fuse.sshfs"]),
    );
    unix::copy_if_present(ctx, "network", Path::new("/etc/samba/smb.conf"));
    unix::copy_if_present(ctx, "network", Path::new("/etc/exports"));
    Ok(())
}
