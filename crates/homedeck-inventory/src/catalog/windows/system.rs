use crate::ctx::Ctx;
use crate::ctx::Step::{Cmd, Note, Ps};
use crate::error::SectionResult;
use crate::exec::CommandSpec;
use crate::model::AdminNeed::{No, Partial, Required};

use super::super::Imp::{self, Code, Steps};
use super::code::quoted;

pub(super) fn lookup(id: &str) -> Option<Imp> {
    Some(match id {
        "power_plans" => Code(power_plans, No),
        "battery" => Code(battery, No),
        "energy_reports" => Code(energy_reports, Partial),
        "current_user" => Steps(
            &[
                Cmd("whoami", "whoami", &["/user"]),
                Ps(
                    "Account source (MicrosoftAccount = signed in with a Microsoft account)",
                    "(Get-LocalUser -Name $env:USERNAME).PrincipalSource",
                ),
                Ps(
                    "Linked Microsoft accounts",
                    r"$k = 'HKCU:\Software\Microsoft\IdentityCRL\StoredIdentities'; if (Test-Path $k) { Get-ChildItem $k | ForEach-Object { $_.PSChildName } } else { 'none' }",
                ),
                Ps(
                    "Domain and Entra ID join",
                    "dsregcmd /status | Select-String 'AzureAdJoined|DomainJoined|WorkplaceJoined|DomainName|TenantName'",
                ),
            ],
            No,
        ),
        "local_users" => Steps(
            &[Ps(
                "",
                "Get-LocalUser | Select-Object Name, Enabled, PrincipalSource, LastLogon, PasswordRequired, Description | Format-Table -AutoSize",
            )],
            No,
        ),
        "local_groups" => Steps(&[Ps("", LOCAL_GROUPS)], No),
        "credential_manager" => Steps(
            &[Cmd("Stored credentials (names only)", "cmdkey", &["/list"])],
            No,
        ),
        "office" => Steps(&[Ps("", OFFICE)], No),
        "installed_programs" => Code(installed_programs, No),
        "store_apps" => Code(store_apps, No),
        "package_managers" => Code(package_managers, No),
        "updates" => Steps(
            &[
                Ps(
                    "Installed updates (KB)",
                    "Get-HotFix | Sort-Object InstalledOn -Descending | Format-Table -AutoSize",
                ),
                Ps(
                    "Update sources",
                    "$sm = New-Object -ComObject Microsoft.Update.ServiceManager; $sm.Services | Select-Object Name, ServiceID, IsDefaultAUService, IsManaged | Format-Table -AutoSize",
                ),
                Ps("Policies", POLICIES),
                Ps("Last 50 history entries", UPDATE_HISTORY),
            ],
            No,
        ),
        "system_features" => Steps(
            &[
                Ps(
                    "Optional features (enabled)",
                    "Get-WindowsOptionalFeature -Online | Where-Object { $_.State -eq 'Enabled' } | Format-Table FeatureName, State -AutoSize",
                ),
                Note(
                    "Windows capabilities (Get-WindowsCapability, dism /get-capabilities) are not collected: the query may contact Windows Update, and this run never uses the network",
                ),
            ],
            Required,
        ),
        "security_status" => Steps(
            &[
                Ps(
                    "Defender",
                    "Get-MpComputerStatus | Select-Object AMServiceEnabled, AntivirusEnabled, RealTimeProtectionEnabled, IsTamperProtected, AntivirusSignatureLastUpdated, QuickScanEndTime, FullScanEndTime, AMProductVersion | Format-List",
                ),
                Ps(
                    "Defender exclusions (keep these: project and build folders)",
                    "Get-MpPreference | Select-Object ExclusionPath, ExclusionExtension, ExclusionProcess, ExclusionIpAddress, ControlledFolderAccessAllowedApplications | Format-List",
                ),
                Ps(
                    "Security Center antivirus products",
                    r"Get-CimInstance -Namespace root\SecurityCenter2 -ClassName AntiVirusProduct | Select-Object displayName, pathToSignedProductExe | Format-Table -AutoSize",
                ),
                Ps(
                    "UAC (EnableLUA 1 = on; ConsentPromptBehaviorAdmin 5 = default, 0 = no prompt)",
                    r"Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' | Select-Object EnableLUA, ConsentPromptBehaviorAdmin, PromptOnSecureDesktop | Format-List",
                ),
            ],
            Partial,
        ),
        "shell_environment" => Steps(
            &[
                Ps(
                    "Execution policy",
                    "Get-ExecutionPolicy -List | Format-Table -AutoSize",
                ),
                Ps(
                    "PowerShell versions",
                    "'Windows PowerShell: ' + $PSVersionTable.PSVersion; if (Get-Command pwsh -ErrorAction SilentlyContinue) { 'pwsh: ' + (pwsh -NoProfile -Command '$PSVersionTable.PSVersion.ToString()') }",
                ),
                Ps(
                    "Modules installed from a gallery",
                    "Get-InstalledModule | Select-Object Name, Version, Repository | Format-Table -AutoSize",
                ),
                Ps(
                    "All available modules",
                    "Get-Module -ListAvailable | Select-Object Name, Version, ModuleType | Sort-Object Name -Unique | Format-Table -AutoSize",
                ),
            ],
            No,
        ),
        "group_policy" => Code(group_policy, Partial),
        "event_log" => Steps(
            &[
                Ps("System log, errors, last 7 days", EVENTS_SYSTEM),
                Ps("Application log, errors, last 7 days", EVENTS_APPLICATION),
                Ps(
                    "Unexpected shutdowns (Kernel-Power 41) and blue screens (1001), last 30 days",
                    EVENTS_CRASHES,
                ),
            ],
            Partial,
        ),
        "scheduled_tasks" => Code(scheduled_tasks, No),
        _ => return None,
    })
}

const LOCAL_GROUPS: &str = r#"foreach ($g in Get-LocalGroup) {
  try { $m = Get-LocalGroupMember -Group $g.Name -ErrorAction Stop
    if ($m) { "[$($g.Name)]"; $m | ForEach-Object { "   $($_.Name)  ($($_.ObjectClass), $($_.PrincipalSource))" } }
  } catch { "[$($g.Name)] - could not be read (often an orphaned SID): net localgroup ""$($g.Name)""" }
}"#;

const OFFICE: &str = r#"$c2r = 'HKLM:\SOFTWARE\Microsoft\Office\ClickToRun\Configuration'
if (Test-Path $c2r) { Get-ItemProperty $c2r | Select-Object ProductReleaseIds, Platform, VersionToReport, UpdateChannel | Format-List }
$ospp = Get-ChildItem "$env:ProgramFiles\Microsoft Office", "${env:ProgramFiles(x86)}\Microsoft Office" -Filter OSPP.VBS -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
if ($ospp) { cscript //nologo "$($ospp.FullName)" /dstatus; '(A Microsoft 365 subscription is tied to the account: signing in after the reinstall is enough.)' }
elseif (-not (Test-Path $c2r)) { 'Office was not found.' }
else { 'OSPP.VBS was not found (usually a Microsoft 365 subscription; the licence is in the account).' }"#;

const UPDATE_HISTORY: &str = r"$searcher = (New-Object -ComObject Microsoft.Update.Session).CreateUpdateSearcher()
$count = $searcher.GetTotalHistoryCount()
if ($count -gt 0) { $searcher.QueryHistory(0, [Math]::Min($count, 50)) | Select-Object Date, @{n='Result';e={ switch ($_.ResultCode) { 2 {'OK'} 3 {'OK with errors'} 4 {'FAILED'} 5 {'Cancelled'} default { $_ } } }}, Title | Format-Table -AutoSize }";

const POLICIES: &str = r#"foreach ($p in 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate','HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU') {
  if (Test-Path $p) { "[$p]"; Get-ItemProperty $p | Select-Object * -ExcludeProperty PS* | Format-List } else { "Not set: $p" }
}"#;

const EVENTS_SYSTEM: &str = r#"try { Get-WinEvent -FilterHashtable @{ LogName = 'System'; Level = 1, 2; StartTime = (Get-Date).AddDays(-7) } -MaxEvents 150 -ErrorAction Stop | Select-Object TimeCreated, Id, LevelDisplayName, ProviderName, @{n='Message';e={ (($_.Message -split "`r?`n")[0]) }} | Format-Table -AutoSize } catch { 'No errors in the System log in 7 days.' }"#;

const EVENTS_APPLICATION: &str = r#"try { Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Level = 1, 2; StartTime = (Get-Date).AddDays(-7) } -MaxEvents 150 -ErrorAction Stop | Select-Object TimeCreated, Id, LevelDisplayName, ProviderName, @{n='Message';e={ (($_.Message -split "`r?`n")[0]) }} | Format-Table -AutoSize } catch { 'No errors in the Application log in 7 days.' }"#;

const EVENTS_CRASHES: &str = r#"try { Get-WinEvent -FilterHashtable @{ LogName = 'System'; Id = 41, 1001; StartTime = (Get-Date).AddDays(-30) } -ErrorAction Stop | Select-Object TimeCreated, Id, ProviderName | Format-Table -AutoSize } catch { 'No unexpected shutdowns or blue screens in 30 days.' }"#;

fn power_plans(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.show("Plans", &CommandSpec::new("powercfg", &["/list"]));
    ctx.show(
        "Active plan",
        &CommandSpec::new("powercfg", &["/getactivescheme"]),
    );
    let listing = ctx.cmd_data("powercfg", &["/list"]).unwrap_or_default();
    let guids: Vec<&str> = listing
        .split_whitespace()
        .filter(|word| is_guid(word))
        .collect();
    let mut exported = 0;
    for guid in guids {
        ctx.check()?;
        if let Some(file) = ctx.backup_path("power", &format!("{guid}.pow")) {
            ctx.run(&CommandSpec::new(
                "powercfg",
                &["/export", &file.display().to_string(), guid],
            ));
            if ctx.expect_file(&file, &format!("power plan {guid}")) {
                exported += 1;
            }
        }
    }
    ctx.line(&format!("plans exported: {exported}"));
    ctx.note("restore with: powercfg /import <file>.pow, then powercfg /setactive <GUID>");
    Ok(())
}

fn is_guid(word: &str) -> bool {
    let parts: Vec<&str> = word.split('-').collect();
    parts.len() == 5
        && [8, 4, 4, 4, 12]
            .iter()
            .zip(&parts)
            .all(|(len, part)| part.len() == *len && part.chars().all(|c| c.is_ascii_hexdigit()))
}

fn battery(ctx: &mut Ctx<'_>) -> SectionResult {
    let has = ctx
        .ps_data("if (Get-CimInstance Win32_Battery) { 'yes' } else { 'no' }")
        .is_some_and(|answer| answer.trim() == "yes");
    if !has {
        ctx.line("No battery detected (a desktop computer).");
        return Ok(());
    }
    if let Some(file) = ctx.diagnostics_path("battery-report.html") {
        ctx.run(&CommandSpec::new(
            "powercfg",
            &["/batteryreport", "/output", &file.display().to_string()],
        ));
        let made = ctx.expect_file(&file, "battery report");
        ctx.line(if made {
            "battery report saved: diagnostics/battery-report.html"
        } else {
            "the battery report could not be created"
        });
    }
    Ok(())
}

fn energy_reports(ctx: &mut Ctx<'_>) -> SectionResult {
    if let Some(file) = ctx.diagnostics_path("sleepstudy-report.html") {
        ctx.run(&CommandSpec::new(
            "powercfg",
            &["/sleepstudy", "/output", &file.display().to_string()],
        ));
        let made = ctx.expect_file(&file, "sleep study");
        ctx.line(if made {
            "sleep study saved (only meaningful with Modern Standby)"
        } else {
            "the sleep study could not be created"
        });
    }
    ctx.check()?;
    ctx.note("the energy report observes the computer for about 30 seconds");
    if let Some(file) = ctx.diagnostics_path("energy-report.html") {
        ctx.run(&CommandSpec::new(
            "powercfg",
            &[
                "/energy",
                "/output",
                &file.display().to_string(),
                "/duration",
                "30",
            ],
        ));
        let made = ctx.expect_file(&file, "energy report");
        ctx.line(if made {
            "energy report saved: diagnostics/energy-report.html"
        } else {
            "the energy report could not be created (administrator rights are needed)"
        });
    }
    Ok(())
}

const PROGRAMS: &str = r"Get-ItemProperty HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*, HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*, HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\* -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName } | Select-Object DisplayName, DisplayVersion, Publisher, InstallDate, InstallLocation | Sort-Object DisplayName";

/// One query, shown as a table and kept as CSV. The registry is the local source of what
/// is installed: no package index is consulted.
fn listing_and_csv(ctx: &mut Ctx<'_>, query: &str, file: &str) {
    let script = format!(
        "$rows = @({query})\n$rows | Format-Table -AutoSize | Out-String -Width 4096\n'{CSV_MARKER}'\n$rows | ConvertTo-Csv -NoTypeInformation"
    );
    let Some(output) = ctx.ps_data(&script) else {
        ctx.note("the query gave no answer");
        return;
    };
    let (table, csv) = split_listing(&output);
    ctx.line(table.trim_end());
    ctx.write_data_file("packages", file, csv);
}

const CSV_MARKER: &str = "===HOMEDECK-CSV===";

/// The table and the CSV of one query that ran once.
fn split_listing(output: &str) -> (&str, &str) {
    match output.split_once(CSV_MARKER) {
        Some((table, csv)) => (table, csv.trim_start()),
        None => (output, ""),
    }
}

fn installed_programs(ctx: &mut Ctx<'_>) -> SectionResult {
    listing_and_csv(ctx, PROGRAMS, "InstalledPrograms.csv");
    Ok(())
}

fn store_apps(ctx: &mut Ctx<'_>) -> SectionResult {
    listing_and_csv(
        ctx,
        "Get-AppxPackage | Select-Object Name, PackageFullName, Version, Publisher | Sort-Object Name",
        "AppxPackages.csv",
    );
    Ok(())
}

fn package_managers(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.heading("winget");
    if ctx.has_tool("winget") {
        ctx.show("", &CommandSpec::new("winget", &["--version"]));
        ctx.note("`winget list` and `winget export` refresh the package sources over the network, so they are not run; the installed programs come from the registry");
    } else {
        ctx.note("winget was not found");
    }
    if ctx.has_tool("choco") {
        ctx.show(
            "Chocolatey packages",
            &CommandSpec::new("choco", &["list", "--local-only"]),
        );
        if let Some(path) = ctx.backup_path("packages", "choco-packages.config") {
            ctx.run(&CommandSpec::new(
                "choco",
                &["export", &path.display().to_string()],
            ));
            ctx.adopt(&path);
            ctx.note("restore with: choco install choco-packages.config -y");
        }
    } else {
        ctx.heading("Chocolatey");
        ctx.note("Chocolatey is not installed");
    }
    if ctx.has_tool("scoop") {
        ctx.show("Scoop packages", &CommandSpec::new("scoop", &["list"]));
        if let Some(json) = ctx.cmd_data("scoop", &["export"]) {
            ctx.write_data_file("packages", "scoop-export.json", &json);
            ctx.note("restore with: scoop import scoop-export.json");
        }
    } else {
        ctx.heading("Scoop");
        ctx.note("Scoop is not installed");
    }
    Ok(())
}

fn group_policy(ctx: &mut Ctx<'_>) -> SectionResult {
    if let Some(file) = ctx.diagnostics_path("gpresult.html") {
        ctx.run(&CommandSpec::new(
            "gpresult",
            &["/h", &file.display().to_string(), "/f"],
        ));
        let made = ctx.expect_file(&file, "group policy report");
        ctx.line(if made {
            "group policy report saved: diagnostics/gpresult.html"
        } else {
            "the group policy report could not be created"
        });
    }
    ctx.show("Summary", &CommandSpec::new("gpresult", &["/r"]));
    Ok(())
}

fn scheduled_tasks(ctx: &mut Ctx<'_>) -> SectionResult {
    let Some(directory) = ctx.backup_dir("scheduled_tasks") else {
        return Ok(());
    };
    let script = format!(
        r#"$tasks = Get-ScheduledTask -ErrorAction SilentlyContinue | Where-Object {{ $_.TaskPath -notlike '\Microsoft*' }}
$tasks | Format-Table TaskName, TaskPath, State -AutoSize
foreach ($t in $tasks) {{
  $safe = ($t.TaskPath + $t.TaskName) -replace '[\\/:*?"<>|]', '_'
  Export-ScheduledTask -TaskName $t.TaskName -TaskPath $t.TaskPath | Out-File (Join-Path {dir} "$safe.xml") -Encoding UTF8
}}"#,
        dir = quoted(&directory)
    );
    ctx.ps("Tasks that are not Microsoft's", &script);
    ctx.triage_dir(&directory, "scheduled_tasks");
    ctx.note("restore with: Register-ScheduledTask -Xml (Get-Content x.xml -Raw) -TaskName <name>");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_run_gives_both_the_table_and_the_csv() {
        let (table, csv) =
            split_listing("Name  Version\n----\nA  1\n===HOMEDECK-CSV===\n\"Name\"\n\"A\"\n");
        assert!(table.contains("A  1") && !table.contains("CSV"));
        assert!(csv.starts_with("\"Name\""));
        assert_eq!(split_listing("only a table"), ("only a table", ""));
    }

    #[test]
    fn a_guid_is_recognised_in_a_powercfg_listing() {
        assert!(is_guid("381b4222-f694-41f0-9685-ff5bb260df2e"));
        assert!(!is_guid("(Balanced)"));
        assert!(!is_guid("381b4222-f694-41f0-9685"));
    }
}
