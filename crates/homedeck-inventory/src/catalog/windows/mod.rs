//! Windows: PowerShell (Windows PowerShell 5.1, UTF-8 both ways) and the system's own
//! tools. Sections that are only listings are data here; the rest are in `code.rs` and
//! `personal.rs`.

mod code;
mod network;
mod personal;
mod system;
mod wifi;

use crate::ctx::Step::{Cmd, Note, Ps};
use crate::model::AdminNeed::{No, Partial, Required};

use super::Imp::{self, Code, Steps};
use super::common;

pub(super) fn lookup(id: &str) -> Option<Imp> {
    Some(match id {
        "system_info" => Steps(
            &[
                Ps("systeminfo", "systeminfo"),
                Ps(
                    "Windows (Get-ComputerInfo)",
                    "Get-ComputerInfo | Format-List",
                ),
            ],
            No,
        ),
        "activation" => Code(code::activation, No),
        "cpu" => Steps(
            &[Ps("", "Get-CimInstance Win32_Processor | Format-List")],
            No,
        ),
        "memory" => Steps(
            &[Ps("", "Get-CimInstance Win32_PhysicalMemory | Format-List")],
            No,
        ),
        "board_firmware" => Steps(
            &[
                Ps(
                    "Motherboard",
                    "Get-CimInstance Win32_BaseBoard | Format-List",
                ),
                Ps("BIOS / UEFI", "Get-CimInstance Win32_BIOS | Format-List"),
            ],
            No,
        ),
        "gpu" => Steps(
            &[Ps(
                "",
                "Get-CimInstance Win32_VideoController | Format-List",
            )],
            No,
        ),
        "security_chip" => Steps(
            &[
                Ps("TPM", "Get-Tpm | Format-List"),
                Ps(
                    "Secure Boot",
                    "try { 'Secure Boot enabled: ' + (Confirm-SecureBootUEFI -ErrorAction Stop) } catch { 'Secure Boot: not supported (legacy BIOS) or not readable without administrator rights.' }",
                ),
                Ps(
                    "Firmware type",
                    r"$fw = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control' -Name PEFirmwareType).PEFirmwareType; 'Firmware type: ' + $(if ($fw -eq 2) { 'UEFI' } else { 'Legacy BIOS' })",
                ),
            ],
            Partial,
        ),
        "monitors" => Steps(
            &[
                Ps("Model, serial number, year", MONITORS),
                Ps("Physical size (cm)", MONITOR_SIZE),
            ],
            No,
        ),
        "disks" => Steps(
            &[
                Ps("Drives", "Get-CimInstance Win32_DiskDrive | Format-List"),
                Ps("Physical disks", "Get-PhysicalDisk | Format-List"),
                Ps("Volumes", "Get-Volume | Format-Table -AutoSize"),
                Ps("Disks", "Get-Disk | Format-List"),
                Ps("Partitions", "Get-Partition | Format-Table -AutoSize"),
            ],
            No,
        ),
        "disk_health" => Steps(
            &[
                Ps("Health", DISK_HEALTH),
                Ps("Reliability counters", DISK_COUNTERS),
                Ps("Failure prediction", FAILURE_PREDICT),
            ],
            Partial,
        ),
        "encryption" => Code(code::bitlocker, Partial),
        "devices" => Steps(&[Ps("", "Get-PnpDevice | Format-Table -AutoSize")], No),
        "device_errors" => Steps(&[Ps("", DEVICE_ERRORS)], No),
        "usb" => Steps(
            &[Ps(
                "",
                "Get-PnpDevice -Class USB -ErrorAction SilentlyContinue | Select-Object FriendlyName, InstanceId, Status | Format-Table -AutoSize",
            )],
            No,
        ),
        "bluetooth" => Steps(
            &[Ps(
                "",
                "Get-PnpDevice -Class Bluetooth -ErrorAction SilentlyContinue | Format-Table -AutoSize",
            )],
            No,
        ),
        "audio" => Steps(
            &[
                Ps(
                    "Sound devices",
                    "Get-CimInstance Win32_SoundDevice | Format-Table Name, Manufacturer, Status -AutoSize",
                ),
                Ps(
                    "Active endpoints (default is a best guess from the registry)",
                    AUDIO_ENDPOINTS,
                ),
            ],
            No,
        ),
        "drivers" => Steps(&[Ps("", "driverquery /v /fo table")], No),
        "drivers_backup" => Code(code::drivers_backup, Required),
        "printers" => Steps(
            &[Ps(
                "",
                "Get-Printer -ErrorAction SilentlyContinue | Format-Table -AutoSize",
            )],
            No,
        ),
        "services" => Steps(
            &[
                Ps("All services", "Get-Service | Format-Table -AutoSize"),
                Ps(
                    "Services outside the Windows folder",
                    r"Get-CimInstance Win32_Service | Where-Object { $_.PathName -notmatch '\\Windows\\' } | Select-Object Name, DisplayName, State, StartMode, PathName | Sort-Object Name | Format-Table -AutoSize",
                ),
            ],
            No,
        ),
        "processes" => Code(common::processes, No),
        "listening_ports" => Code(common::listening_ports, No),
        "startup_programs" => Code(common::startup_programs, No),
        "environment_variables" => Code(common::environment_variables, No),
        "path_entries" => Code(common::path_entries, No),
        "hosts_file" => Code(common::hosts_file, No),
        "ssh_keys" => Code(common::ssh_keys, No),
        "config_backup" => Code(common::config_backup, No),
        "fonts" => Code(common::fonts, No),
        "browsers_chromium" => Code(common::chromium, No),
        "browsers_firefox" => Code(common::firefox, No),
        "git" => Code(common::git, No),
        "go" => Code(common::go, No),
        "rust" => Code(common::rust, No),
        "cpp_toolchain" => Code(common::cpp_toolchain, No),
        "dotnet" => Code(common::dotnet, No),
        "node" => Code(common::node, No),
        "python" => Code(common::python, No),
        "vscode" => Code(common::vscode, No),
        "docker" => Code(common::docker, No),
        "user_folder_sizes" => Code(common::user_folder_sizes, No),
        "easy_to_lose_data" => Code(common::easy_to_lose_data, No),
        "wsl" => Steps(
            &[
                Cmd("Distributions", "wsl", &["-l", "-v"]),
                Note(
                    "a whole distribution is backed up with: wsl --export <name> <file>.tar (large, slow; not done here)",
                ),
            ],
            No,
        ),
        "visual_studio" => Code(code::visual_studio, No),
        _ => {
            return network::lookup(id)
                .or_else(|| system::lookup(id))
                .or_else(|| personal::lookup(id));
        }
    })
}

const MONITORS: &str = r"Get-CimInstance -Namespace root\wmi -ClassName WmiMonitorID -ErrorAction Stop | ForEach-Object {
  function S($a) { if ($a) { (($a | Where-Object { $_ -ne 0 }) | ForEach-Object { [char]$_ }) -join '' } }
  [pscustomobject]@{ Manufacturer = S $_.ManufacturerName; Model = S $_.UserFriendlyName; ProductCode = S $_.ProductCodeID; Serial = S $_.SerialNumberID; Year = $_.YearOfManufacture; Active = $_.Active }
} | Format-Table -AutoSize";

const MONITOR_SIZE: &str = r"Get-CimInstance -Namespace root\wmi -ClassName WmiMonitorBasicDisplayParams -ErrorAction Stop | Select-Object InstanceName, MaxHorizontalImageSize, MaxVerticalImageSize | Format-Table -AutoSize";

const DISK_HEALTH: &str = "Get-PhysicalDisk | Select-Object FriendlyName, MediaType, HealthStatus, OperationalStatus, @{n='SizeGB';e={[math]::Round($_.Size/1GB,1)}} | Format-Table -AutoSize";

const DISK_COUNTERS: &str = r"Get-PhysicalDisk | ForEach-Object {
  $disk = $_; $c = $disk | Get-StorageReliabilityCounter -ErrorAction SilentlyContinue
  if ($c) { [pscustomobject]@{ Disk = $disk.FriendlyName; TempC = $c.Temperature; TempMaxC = $c.TemperatureMax; WearPercent = $c.Wear; PowerOnHours = $c.PowerOnHours; ReadErrors = $c.ReadErrorsTotal; WriteErrors = $c.WriteErrorsTotal; StartStopCycles = $c.StartStopCycleCount } }
} | Format-Table -AutoSize
'(Wear = SSD wear in percent, 0 = new. Empty values mean the driver does not report them; use a SMART tool.)'";

const FAILURE_PREDICT: &str = r"Get-CimInstance -Namespace root\wmi -ClassName MSStorageDriver_FailurePredictStatus -ErrorAction Stop | Select-Object InstanceName, PredictFailure, Reason | Format-Table -AutoSize";

const DEVICE_ERRORS: &str = r"$bad = Get-CimInstance Win32_PnPEntity | Where-Object { $_.ConfigManagerErrorCode -ne 0 }
if ($bad) {
  $bad | Select-Object Name, PNPClass, ConfigManagerErrorCode, DeviceID | Format-Table -AutoSize
  '(Code 28 = no driver, 22 = disabled, 10 = cannot start, 43 = the device reported an error)'
} else { 'No devices with errors.' }";

const AUDIO_ENDPOINTS: &str = r#"$mm = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio'
foreach ($kind in @('Render', 'Capture')) {
  $label = if ($kind -eq 'Render') { 'Output (speakers, headphones)' } else { 'Input (microphones)' }
  $list = foreach ($ep in (Get-ChildItem "$mm\$kind" -ErrorAction SilentlyContinue)) {
    $p = Get-ItemProperty $ep.PSPath
    if ($p.DeviceState -ne 1) { continue }
    $props = Get-ItemProperty (Join-Path $ep.PSPath 'Properties') -ErrorAction SilentlyContinue
    [pscustomobject]@{ Device = "$($props.'{a45c254e-df1c-4efd-8020-67d146a850e0},2') ($($props.'{b3f8fa53-0004-438e-9003-51a46e139bfc},6'))" }
  }
  "$label - active:"
  $list | Format-Table -AutoSize
}"#;
