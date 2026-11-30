use std::fs;
use std::path::PathBuf;

use crate::ctx::Ctx;
use crate::ctx::Step::{Note, Ps};
use crate::error::SectionResult;
use crate::exec::CommandSpec;
use crate::model::AdminNeed::{No, Partial, Required};

use super::super::Imp::{self, Code, Steps};
use super::code::quoted;

pub(super) fn lookup(id: &str) -> Option<Imp> {
    Some(match id {
        "language_region" => Steps(
            &[
                Ps(
                    "Interface languages and layouts",
                    "Get-WinUserLanguageList | Format-List",
                ),
                Ps(
                    "Installed language packs",
                    "Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language*' -and $_.State -eq 'Installed' } | Format-Table Name, State -AutoSize",
                ),
                Ps("System locale", "Get-WinSystemLocale | Format-List"),
                Ps("Date, time and number format", "Get-Culture | Format-List"),
                Ps("Region", "Get-WinHomeLocation | Format-List"),
                Ps("Time zone", "Get-TimeZone | Format-List"),
            ],
            Partial,
        ),
        "keyboard" => Steps(
            &[
                Ps("Default input method", "Get-WinDefaultInputMethodOverride"),
                Ps("Layouts in use (Preload)", KEYBOARD_PRELOAD),
                Ps("Switching hotkeys (Toggle)", KEYBOARD_TOGGLE),
                Note(
                    "Toggle: Hotkey / Language Hotkey / Layout Hotkey: 1 = Alt+Shift, 2 = Ctrl+Shift, 3 = off, 4 = the grave-accent key",
                ),
            ],
            No,
        ),
        "display_settings" => Steps(
            &[
                Ps("Screens", SCREENS),
                Note(
                    "sizes may be reduced by the scaling factor; the real resolution is under Graphics",
                ),
                Ps(
                    "Scaling (LogPixels: 96 = 100%, 120 = 125%, 144 = 150%, 192 = 200%)",
                    r"Get-ItemProperty 'HKCU:\Control Panel\Desktop' | Select-Object LogPixels, Win8DpiScaling | Format-List",
                ),
                Ps("Per-monitor scaling", PER_MONITOR),
            ],
            No,
        ),
        "desktop_settings" => Code(desktop_settings, No),
        "user_folders" => Steps(
            &[
                Ps(
                    "User Shell Folders",
                    r"Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders' | Select-Object * -ExcludeProperty PS* | Format-List",
                ),
                Note(
                    "if Documents or Desktop point into OneDrive or another disk, the folders were moved",
                ),
            ],
            No,
        ),
        "default_apps" => Code(default_apps, Required),
        "registry_backup" => Code(registry_backup, No),
        "certificates" => Code(certificates, No),
        _ => return None,
    })
}

const KEYBOARD_PRELOAD: &str = r#"foreach ($k in 'HKCU:\Keyboard Layout\Preload','HKCU:\Keyboard Layout\Substitutes') { if (Test-Path $k) { "[$k]"; Get-ItemProperty $k | Select-Object * -ExcludeProperty PS* | Format-List } }"#;

const KEYBOARD_TOGGLE: &str = r"if (Test-Path 'HKCU:\Keyboard Layout\Toggle') { Get-ItemProperty 'HKCU:\Keyboard Layout\Toggle' | Select-Object * -ExcludeProperty PS* | Format-List } else { 'Not set.' }";

const SCREENS: &str = r#"Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.Screen]::AllScreens | Select-Object DeviceName, Primary, @{n='Bounds';e={ "$($_.Bounds.Width)x$($_.Bounds.Height) @ ($($_.Bounds.X),$($_.Bounds.Y))" }}, @{n='WorkingArea';e={ "$($_.WorkingArea.Width)x$($_.WorkingArea.Height)" }}, BitsPerPixel | Format-Table -AutoSize"#;

const PER_MONITOR: &str = r"$pm = 'HKCU:\Control Panel\Desktop\PerMonitorSettings'
if (Test-Path $pm) { Get-ChildItem $pm | ForEach-Object { [pscustomobject]@{ Monitor = $_.PSChildName; DpiValue = (Get-ItemProperty $_.PSPath).DpiValue } } | Format-Table -AutoSize } else { 'No per-monitor settings.' }";

const EXPLORER: &str = r"Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' | Select-Object * -ExcludeProperty PS* | Format-List";

const THEME: &str = r"Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' | Select-Object * -ExcludeProperty PS* | Format-List";

fn desktop_settings(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ps("Explorer options", EXPLORER);
    ctx.note("Hidden: 1 = show hidden files; HideFileExt: 0 = show extensions; ShowSuperHidden: 1 = system files; LaunchTo: 1 = This PC");
    ctx.ps("Theme (0 = dark, 1 = light)", THEME);
    ctx.check()?;
    let wallpaper = ctx
        .ps_data(r"(Get-ItemProperty 'HKCU:\Control Panel\Desktop').WallPaper")
        .map(|text| text.trim().to_string())
        .unwrap_or_default();
    ctx.heading("Wallpaper and themes (copied)");
    ctx.line(&format!("wallpaper: {wallpaper}"));
    if !wallpaper.is_empty() {
        ctx.copy_file_to("theme", &PathBuf::from(&wallpaper), None);
    }
    let roaming = std::env::var_os("APPDATA").map(PathBuf::from);
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    if let Some(roaming) = &roaming {
        let transcoded = roaming
            .join("Microsoft")
            .join("Windows")
            .join("Themes")
            .join("TranscodedWallpaper");
        ctx.copy_file_to("theme", &transcoded, Some("TranscodedWallpaper.jpg"));
    }
    if let Some(local) = &local {
        let themes = local.join("Microsoft").join("Windows").join("Themes");
        if themes.is_dir() {
            ctx.copy_tree_to("theme", &themes, "Themes");
        }
    }
    ctx.heading("Taskbar and Start menu");
    if let Some(roaming) = &roaming {
        let pins = roaming
            .join("Microsoft")
            .join("Internet Explorer")
            .join("Quick Launch")
            .join("User Pinned")
            .join("TaskBar");
        if pins.is_dir() {
            for entry in fs::read_dir(&pins).into_iter().flatten().flatten() {
                ctx.line(&entry.file_name().to_string_lossy());
            }
            ctx.copy_tree_to("taskbar", &pins, "TaskBar_pins");
        }
    }
    if let Some(file) = ctx.backup_path("taskbar", "Taskband.reg") {
        ctx.run(&CommandSpec::new(
            "reg",
            &[
                "export",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Taskband",
                &file.display().to_string(),
                "/y",
            ],
        ));
        ctx.adopt(&file);
    }
    if let Some(local) = &local {
        let state = local
            .join("Packages")
            .join("Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy")
            .join("LocalState");
        for name in ["start2.bin", "start.bin"] {
            ctx.copy_file_to("taskbar", &state.join(name), None);
        }
    }
    ctx.note("start2.bin is restored by copying it back while Explorer is stopped; it works within one Windows 11 version");
    Ok(())
}

fn default_apps(ctx: &mut Ctx<'_>) -> SectionResult {
    let Some(file) = ctx.backup_path("default_apps", "DefaultAppAssociations.xml") else {
        return Ok(());
    };
    let output = ctx.run(&CommandSpec::new(
        "dism",
        &[
            "/Online",
            &format!("/Export-DefaultAppAssociations:{}", file.display()),
        ],
    ));
    if file.is_file() {
        ctx.adopt(&file);
        ctx.line("file associations saved: backup/default_apps/DefaultAppAssociations.xml");
        if let Ok(text) = fs::read_to_string(&file) {
            ctx.write_data_file("default_apps", "DefaultAppAssociations.xml", &text);
        }
        ctx.note("restore with: Dism /Online /Import-DefaultAppAssociations:<file>");
    } else {
        ctx.fail_step("Dism could not export the associations");
        ctx.line(&format!("not created (exit {:?})", output.outcome));
    }
    Ok(())
}

/// Keys whose exports hold no program credentials.
const PLAIN_KEYS: &[(&str, &str)] = &[
    (
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        "Explorer_Advanced.reg",
    ),
    (r"HKCU\Keyboard Layout", "HKCU_KeyboardLayout.reg"),
    (r"HKCU\Control Panel", "HKCU_ControlPanel.reg"),
];

/// Keys that carry program settings and may carry their tokens.
const PRIVATE_KEYS: &[(&str, &str)] = &[
    (r"HKCU\Software", "HKCU_Software_FULL.reg"),
    (r"HKCU\Environment", "HKCU_Environment.reg"),
];

const SKIP_VENDORS: &[&str] = &[
    "Microsoft",
    "Classes",
    "Policies",
    "Wow6432Node",
    "RegisteredApplications",
    "Clients",
];

fn registry_backup(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.note("do not import a whole export into a new system: take only the branches of the programs you reinstalled");
    for (key, name) in PLAIN_KEYS {
        ctx.check()?;
        if let Some(file) = ctx.backup_path("registry", name) {
            export_key(ctx, key, &file);
            ctx.adopt(&file);
        }
    }
    ctx.heading("Program settings (may hold tokens: kept in SECRETS/ only)");
    if !ctx.wants_secrets() {
        ctx.note("not exported: secrets are not included in this run");
        return Ok(());
    }
    for (key, name) in PRIVATE_KEYS {
        ctx.check()?;
        if let Some(file) = ctx.secret_path(&format!("registry/{name}")) {
            export_key(ctx, key, &file);
            ctx.adopt_secret(&file);
        }
    }
    let vendors = ctx
        .cmd_data("reg", &["query", r"HKCU\Software"])
        .unwrap_or_default();
    for line in vendors.lines().map(str::trim) {
        ctx.check()?;
        let Some(vendor) = line
            .rsplit('\\')
            .next()
            .filter(|_| line.starts_with("HKEY_CURRENT_USER"))
        else {
            continue;
        };
        if SKIP_VENDORS.contains(&vendor) {
            continue;
        }
        let file_name = format!("PerVendor/{}.reg", crate::safety::safe_name(vendor));
        if let Some(file) = ctx.secret_path(&format!("registry/{file_name}")) {
            export_key(ctx, &format!(r"HKCU\Software\{vendor}"), &file);
            ctx.adopt_secret(&file);
        }
    }
    Ok(())
}

/// `reg export`, and a file over the size limit is deleted again with a note.
fn export_key(ctx: &mut Ctx<'_>, key: &str, file: &std::path::Path) {
    ctx.run(&CommandSpec::new(
        "reg",
        &["export", key, &file.display().to_string(), "/y"],
    ));
    let size = fs::metadata(file).map_or(0, |m| m.len());
    if size > ctx_limit(ctx) {
        let _ = fs::remove_file(file);
        ctx.line(&format!(
            "{key}: skipped, the export is {size} bytes (over the size limit)"
        ));
    } else if size > 0 {
        ctx.line(&format!("{key}: {} KB", size / 1024));
    } else {
        ctx.line(&format!("{key}: not exported"));
    }
}

fn ctx_limit(ctx: &Ctx<'_>) -> u64 {
    ctx.max_file_bytes()
}

const CERT_KNOWN: &str = "Microsoft|DigiCert|GlobalSign|Sectigo|COMODO|USERTrust|Entrust|VeriSign|GeoTrust|thawte|Go Daddy|Starfield|ISRG|Baltimore|QuoVadis|IdenTrust|Certum|Amazon|Google Trust|AAA Certificate|SwissSign|Buypass|T-Telesec|Telia|Actalis|Hongkong Post|Certigna|D-TRUST|SSL.com|Symantec|Equifax|AddTrust|Network Solutions|Izenpe|Autoridad|HARICA|Atos|Chambers|Global Chambersign|SecureTrust|Trustwave|XRamp|emSign|NAVER|Microsec|OISTE|UCA|TWCA|SECOM|GDCA|vTrus|Certainly|E-Tugra|TeliaSonera|Cisco|AffirmTrust|Hellenic|ACCV|FNMT|Staat der Nederlanden|KISA|CFCA|Security Communication";

fn certificates(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ps(
        "Personal store of this user",
        "Get-ChildItem Cert:\\CurrentUser\\My | Select-Object Subject, Issuer, NotAfter, HasPrivateKey, Thumbprint | Format-Table -AutoSize",
    );
    ctx.note("certificates with a private key are exported by hand to a .pfx with a password (certmgr.msc); private keys are never touched here");
    let Some(directory) = ctx.backup_dir("certificates") else {
        return Ok(());
    };
    let dir = quoted(&directory);
    let user_roots = format!(
        r#"$key = 'HKCU:\Software\Microsoft\SystemCertificates\Root\Certificates'
if (Test-Path $key) {{
  $certs = foreach ($t in (Get-ChildItem $key).PSChildName) {{ Get-Item "Cert:\CurrentUser\Root\$t" -ErrorAction SilentlyContinue }}
  $certs | Select-Object Subject, Issuer, NotAfter, Thumbprint | Format-Table -AutoSize
  foreach ($c in $certs) {{ Export-Certificate -Cert $c -FilePath (Join-Path {dir} "UserRoot_$($c.Thumbprint).cer") | Out-Null }}
}} else {{ 'none' }}"#
    );
    ctx.ps(
        "Trusted roots added by this user (public part exported)",
        &user_roots,
    );
    let machine_roots = format!(
        r#"$lm = Get-ChildItem Cert:\LocalMachine\Root | Where-Object {{ $_.Issuer -notmatch '{CERT_KNOWN}' }}
$lm | Select-Object Subject, Issuer, NotBefore, NotAfter, Thumbprint | Format-Table -AutoSize
foreach ($c in $lm) {{ Export-Certificate -Cert $c -FilePath (Join-Path {dir} "MachineRoot_$($c.Thumbprint).cer") | Out-Null }}"#
    );
    ctx.ps(
        "Machine roots not from the usual public authorities (a heuristic on the issuer name)",
        &machine_roots,
    );
    ctx.adopt(&directory);
    ctx.note("restore with: Import-Certificate -FilePath x.cer -CertStoreLocation Cert:\\LocalMachine\\Root");
    Ok(())
}
