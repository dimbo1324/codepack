use std::path::{Path, PathBuf};

use crate::ctx::{Ctx, Secret};
use crate::error::SectionResult;
use crate::exec::CommandSpec;

/// A path as a single-quoted PowerShell string.
pub(super) fn quoted(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "''"))
}

pub(super) fn activation(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ps(
        "Edition and activation (slmgr /dli)",
        r"cscript //nologo $env:SystemRoot\System32\slmgr.vbs /dli",
    );
    let embedded = ctx
        .ps_data("$k = (Get-CimInstance -Query 'select * from SoftwareLicensingService').OA3xOriginalProductKey; if ($k) { 'yes' } else { 'no' }")
        .map(|answer| answer.trim().to_string());
    ctx.heading("Product key");
    match embedded.as_deref() {
        Some("yes") => {
            ctx.line("A product key is embedded in the firmware (OEM).");
            if ctx.wants_secrets() {
                if let Some(key) = ctx.ps_data(
                    "(Get-CimInstance -Query 'select * from SoftwareLicensingService').OA3xOriginalProductKey",
                ) {
                    ctx.secret_file(
                        "windows_product_key.txt",
                        "the product key",
                        &Secret::new(format!("Windows product key (firmware): {}", key.trim())),
                    );
                }
            } else {
                ctx.note("the key itself was not read: secrets are not included in this run");
            }
        }
        Some(_) => ctx.line(
            "No key is embedded in the firmware: typical of a digital licence tied to an account or to the hardware.",
        ),
        None => ctx.note("could not tell whether a key is embedded"),
    }
    Ok(())
}

const BITLOCKER_STATUS: &str = "Get-BitLockerVolume -ErrorAction Stop | Select-Object MountPoint, VolumeType, VolumeStatus, ProtectionStatus, EncryptionMethod, EncryptionPercentage, LockStatus, @{n='ProtectorTypes';e={($_.KeyProtector.KeyProtectorType) -join ', '}} | Format-List";

const BITLOCKER_KEYS: &str = r#"$vols = Get-BitLockerVolume -ErrorAction Stop | Where-Object { $_.KeyProtector.Count -gt 0 }
foreach ($v in $vols) {
  "===== Volume $($v.MountPoint) ====="
  $v.KeyProtector | Where-Object { $_.KeyProtectorType -eq 'RecoveryPassword' } | Select-Object KeyProtectorId, RecoveryPassword | Format-List
  manage-bde -protectors -get $v.MountPoint
}"#;

/// The status of every volume goes in the report; the recovery keys, only into
/// `SECRETS/`, and only when asked for.
pub(super) fn bitlocker(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ps("Status of every volume", BITLOCKER_STATUS);
    ctx.heading("Recovery keys");
    if !ctx.wants_secrets() {
        ctx.note("not read: secrets are not included in this run");
        return Ok(());
    }
    match ctx.ps_data(BITLOCKER_KEYS) {
        Some(keys) if !keys.trim().is_empty() => {
            ctx.secret_file(
                "BitLocker_Recovery_Keys.txt",
                "the recovery keys",
                &Secret::new(format!(
                    "BITLOCKER RECOVERY KEYS\nKeep this file off the disk you are about to wipe.\n{keys}"
                )),
            );
            ctx.note("the keys are also at account.microsoft.com/devices/recoverykey for a Microsoft account");
        }
        _ => ctx.note("no recovery keys could be read (administrator rights are needed, or no volume is protected)"),
    }
    Ok(())
}

pub(super) fn drivers_backup(ctx: &mut Ctx<'_>) -> SectionResult {
    let Some(directory) = ctx.backup_dir("drivers") else {
        return Ok(());
    };
    let target = quoted(&directory);
    let exported = ctx.ps(
        "Export-WindowsDriver",
        &format!(
            "Export-WindowsDriver -Online -Destination {target} -ErrorAction Stop | Select-Object ProviderName, ClassName, Version, Date, OriginalFileName | Format-Table -AutoSize"
        ),
    );
    if !exported {
        ctx.ps(
            "pnputil fallback",
            &format!("pnputil /export-driver * {target}"),
        );
    }
    ctx.adopt(&directory);
    ctx.note(r#"restore with: pnputil /add-driver "<folder>\*.inf" /subdirs /install"#);
    Ok(())
}

pub(super) fn visual_studio(ctx: &mut Ctx<'_>) -> SectionResult {
    let installer = std::env::var_os("ProgramFiles(x86)").map(|root| {
        PathBuf::from(root)
            .join("Microsoft Visual Studio")
            .join("Installer")
    });
    let Some(installer) = installer else {
        ctx.note("Visual Studio is not installed");
        return Ok(());
    };
    let vswhere = installer.join("vswhere.exe");
    if !vswhere.is_file() {
        ctx.note("Visual Studio is not installed");
        return Ok(());
    }
    let program = vswhere.display().to_string();
    ctx.show(
        "Installations",
        &CommandSpec::new(&program, &["-all", "-products", "*", "-format", "text"]),
    );
    let paths = ctx
        .cmd_data(
            &program,
            &["-all", "-products", "*", "-property", "installationPath"],
        )
        .unwrap_or_default();
    let setup = installer.join("setup.exe");
    for (number, path) in paths
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .enumerate()
    {
        ctx.check()?;
        let Some(config) = ctx.backup_path("visual_studio", &format!("vs_{}.vsconfig", number + 1))
        else {
            continue;
        };
        let output = ctx.run(&CommandSpec::new(
            &setup.display().to_string(),
            &[
                "export",
                "--installPath",
                path,
                "--config",
                &config.display().to_string(),
                "--quiet",
            ],
        ));
        ctx.adopt(&config);
        ctx.line(&format!(
            "components of {path}: {}",
            if output.usable() && config.is_file() {
                "saved"
            } else {
                "could not be exported"
            }
        ));
    }
    ctx.note(
        "restore in Visual Studio Installer > More > Import configuration > the .vsconfig file",
    );
    Ok(())
}
