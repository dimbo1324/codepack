import type { AutostartEntry, EnvironmentReport } from "../../types";
import { MOCK_HOME } from "./app";

export const ENVIRONMENT: EnvironmentReport = {
  os: "windows",
  arch: "x86_64",
  tools: [
    {
      id: "git",
      name: "Git",
      version: "2.51.0",
      path: "C:\\Program Files\\Git\\cmd\\git.exe",
      status: "found",
    },
    {
      id: "node",
      name: "Node.js",
      version: "24.9.0",
      path: "C:\\Program Files\\nodejs\\node.exe",
      status: "found",
    },
    {
      id: "rustc",
      name: "Rust",
      version: "1.90.0",
      path: `${MOCK_HOME}\\.cargo\\bin\\rustc.exe`,
      status: "found",
    },
    {
      id: "python",
      name: "Python",
      version: null,
      path: `${MOCK_HOME}\\AppData\\Local\\Microsoft\\WindowsApps\\python.exe`,
      status: "timeout",
    },
    {
      id: "java",
      name: "Java",
      version: null,
      path: "C:\\Program Files\\Java\\bin\\java.exe",
      status: "error",
    },
    { id: "docker", name: "Docker", version: null, path: null, status: "missing" },
  ],
  variables: [
    { name: "APPDATA", value: `${MOCK_HOME}\\AppData\\Roaming`, masked: false },
    { name: "DATABASE_URL", value: "<REDACTED>", masked: true },
    { name: "EDITOR", value: "code --wait", masked: false },
    { name: "GITHUB_TOKEN", value: "<REDACTED>", masked: true },
    { name: "JAVA_HOME", value: "C:\\Program Files\\Java", masked: false },
    { name: "NUMBER_OF_PROCESSORS", value: "16", masked: false },
    { name: "TEMP", value: `${MOCK_HOME}\\AppData\\Local\\Temp`, masked: false },
  ],
  path_entries: [
    { path: "C:\\Windows\\system32", exists: true, duplicate: false },
    { path: "C:\\Program Files\\Git\\cmd", exists: true, duplicate: false },
    { path: "C:\\Program Files\\nodejs", exists: true, duplicate: false },
    { path: "C:\\tools\\old-sdk\\bin", exists: false, duplicate: false },
    { path: `${MOCK_HOME}\\.cargo\\bin`, exists: true, duplicate: false },
    { path: "C:\\Program Files\\nodejs", exists: true, duplicate: true },
  ],
};

const RUN_KEY = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const MACHINE_RUN_KEY = "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run";
const STARTUP_FOLDER = `${MOCK_HOME}\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Startup`;

export const AUTOSTART: AutostartEntry[] = [
  {
    name: "OneDrive",
    command: '"C:\\Program Files\\Microsoft OneDrive\\OneDrive.exe" /background',
    source: "registry_run",
    scope: "user",
    enabled: true,
    location: RUN_KEY,
    can_toggle: true,
    toggle_blocked: null,
    fingerprint: "fp-onedrive",
  },
  {
    name: "Slack",
    command: `"${MOCK_HOME}\\AppData\\Local\\slack\\slack.exe" --startup`,
    source: "registry_run",
    scope: "user",
    enabled: false,
    location: RUN_KEY,
    can_toggle: true,
    toggle_blocked: null,
    fingerprint: "fp-slack",
  },
  {
    name: "SecurityHealth",
    command: "%windir%\\system32\\SecurityHealthSystray.exe",
    source: "registry_run",
    scope: "machine",
    enabled: true,
    location: MACHINE_RUN_KEY,
    can_toggle: false,
    toggle_blocked: "machine_wide",
    fingerprint: "fp-securityhealth",
  },
  {
    name: "DriverCleanup",
    command: "C:\\Program Files\\Driver\\cleanup.exe --token <REDACTED>",
    source: "registry_run_once",
    scope: "machine",
    enabled: null,
    location: `${MACHINE_RUN_KEY}Once`,
    can_toggle: false,
    toggle_blocked: "machine_wide",
    fingerprint: "fp-drivercleanup",
  },
  {
    name: "sync-notes",
    command: `${MOCK_HOME}\\scripts\\sync-notes.cmd`,
    source: "startup_folder",
    scope: "user",
    enabled: true,
    location: `${STARTUP_FOLDER}\\sync-notes.lnk`,
    can_toggle: true,
    toggle_blocked: null,
    fingerprint: "fp-sync-notes",
  },
];
