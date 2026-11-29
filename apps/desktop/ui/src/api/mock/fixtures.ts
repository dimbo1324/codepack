import type {
  AppInfo,
  Config,
  FileStatus,
  Finding,
  HistoryEntry,
  PortInfo,
  ProcessInfo,
  ProjectProfileSummary,
  TreeNode,
} from "../types";

export const MOCK_HOME = "C:\\Users\\demo";
export const MOCK_DESKTOP = `${MOCK_HOME}\\Desktop`;
export const MOCK_PROJECT = `${MOCK_HOME}\\projects\\orbit-shop`;

export function defaultConfig(): Config {
  return {
    schema_version: 3,
    last_root: "",
    text_file_size_limit_enabled: true,
    max_text_file_mb: 2,
    redact_secrets: true,
    keep_staging_folder: false,
    include_project_in_zip: true,
    extra_ignored_dirs: [],
    export_profile: "ai_full",
    safe_export_mode: "balanced",
    zip_part_limit_mb: 0,
    diff_export_mode: "all",
    archive_format: "zip",
    diff_base_ref: "",
    diff_target_ref: "",
    include_git_patch: false,
    custom_excluded_files: [],
    custom_excluded_extensions: [],
    always_include_files: [],
    always_include_dirs: [],
    incremental_export_enabled: false,
    developer_context: "",
    theme: "system",
    watch_enabled: false,
    watch_clipboard_auto_update: false,
    ui_zoom: 1,
    language: "en",
    prompt_goals: [],
    history_keep_last_n: 0,
    token_budget: 0,
    ai_handoff_agent: "claude",
    ai_handoff_question: "",
    ui_zoom_auto: true,
    ai_api_enabled: false,
    ai_api_provider: "anthropic",
    ai_api_model: "",
    ai_api_question: "",
    redaction_labels: false,
    strict_token_checksums: false,
    artifact_language: "en",
    log_verbose: false,
    log_max_file_mb: 10,
    log_retention_days: 14,
    log_total_cap_mb: 100,
  };
}

export const APP_INFO: AppInfo = {
  version: "2.1.0-mock",
  presets: [
    {
      name: "claude",
      description: "Full context, balanced safety",
      export_profile: "ai_full",
      safe_export_mode: "balanced",
    },
    {
      name: "chatgpt",
      description: "Compact context, safe mode",
      export_profile: "ai_compact",
      safe_export_mode: "safe",
    },
  ],
  profiles: [
    { key: "ai_full", label: "AI — full context" },
    { key: "ai_compact", label: "AI — compact" },
    { key: "review", label: "Code review" },
    { key: "archive", label: "Plain archive" },
  ],
  project_config_file_name: ".codepack.toml",
  network_access: "none",
};

interface FileSpec {
  path: string;
  size: number;
  status: FileStatus;
  reason?: string;
  severity?: string;
}

const FILES: FileSpec[] = [
  { path: "README.md", size: 4_812, status: "included" },
  { path: "package.json", size: 1_640, status: "included" },
  {
    path: ".env",
    size: 220,
    status: "warning",
    reason: "Sensitive file name",
    severity: "critical",
  },
  { path: ".env.example", size: 180, status: "included" },
  { path: "src\\main.ts", size: 2_204, status: "included" },
  { path: "src\\app\\App.tsx", size: 6_930, status: "included" },
  { path: "src\\app\\routes.ts", size: 1_101, status: "included" },
  { path: "src\\api\\client.ts", size: 9_420, status: "included" },
  {
    path: "src\\api\\keys.ts",
    size: 512,
    status: "warning",
    reason: "Possible secret",
    severity: "high",
  },
  { path: "src\\cart\\Cart.tsx", size: 7_311, status: "included" },
  { path: "src\\cart\\cartMath.ts", size: 2_980, status: "included" },
  { path: "src\\cart\\cartMath.test.ts", size: 3_402, status: "included" },
  { path: "src\\styles\\theme.css", size: 5_004, status: "included" },
  { path: "public\\logo.png", size: 48_221, status: "excluded", reason: "Binary file" },
  { path: "public\\favicon.ico", size: 4_286, status: "excluded", reason: "Binary file" },
  { path: "server\\main.go", size: 8_870, status: "included" },
  { path: "server\\db\\migrations.sql", size: 3_301, status: "included" },
  {
    path: "server\\certs\\dev.pem",
    size: 1_704,
    status: "warning",
    reason: "Private key",
    severity: "critical",
  },
  { path: "dist\\bundle.js", size: 402_118, status: "excluded", reason: "Build output" },
  { path: "docs\\architecture.md", size: 12_400, status: "included" },
];

export function buildTree(overrides: Record<string, boolean>): TreeNode {
  const root: TreeNode = {
    name: "orbit-shop",
    path: "",
    is_dir: true,
    status: "included",
    reason: null,
    severity: null,
    size: null,
    children: [],
  };
  for (const spec of FILES) {
    const parts = spec.path.split("\\");
    let node = root;
    parts.forEach((part, index) => {
      const path = parts.slice(0, index + 1).join("\\");
      const isFile = index === parts.length - 1;
      let child = node.children?.find((candidate) => candidate.name === part);
      if (!child) {
        const forced = overrides[path];
        const status: FileStatus = isFile
          ? forced === undefined
            ? spec.status
            : forced
              ? "included"
              : "excluded"
          : "included";
        child = {
          name: part,
          path,
          is_dir: !isFile,
          status,
          reason: isFile ? (spec.reason ?? null) : null,
          severity: isFile ? (spec.severity ?? null) : null,
          size: isFile ? spec.size : null,
          children: isFile ? null : [],
        };
        node.children?.push(child);
      }
      node = child;
    });
  }
  aggregate(root);
  return root;
}

function aggregate(node: TreeNode): FileStatus {
  if (!node.is_dir) return node.status;
  const statuses = (node.children ?? []).map(aggregate);
  node.status = statuses.includes("warning")
    ? "warning"
    : statuses.includes("excluded") && !statuses.includes("included")
      ? "excluded"
      : "included";
  return node.status;
}

export function countTree(node: TreeNode): { included: number; excluded: number; bytes: number } {
  if (!node.is_dir) {
    const included = node.status === "included";
    return {
      included: included ? 1 : 0,
      excluded: included ? 0 : 1,
      bytes: included ? (node.size ?? 0) : 0,
    };
  }
  return (node.children ?? []).map(countTree).reduce(
    (sum, part) => ({
      included: sum.included + part.included,
      excluded: sum.excluded + part.excluded,
      bytes: sum.bytes + part.bytes,
    }),
    { included: 0, excluded: 0, bytes: 0 },
  );
}

export const FINDINGS: Finding[] = [
  {
    kind: "sensitive_file",
    severity: "critical",
    confidence: "high",
    file: ".env",
    line: null,
    rule: "sensitive-name",
    message: "Environment file with credentials",
  },
  {
    kind: "potential_secret",
    severity: "high",
    confidence: "medium",
    file: "src\\api\\keys.ts",
    line: 4,
    rule: "generic-api-key",
    message: "Looks like an API key: <REDACTED>",
  },
  {
    kind: "sensitive_file",
    severity: "critical",
    confidence: "high",
    file: "server\\certs\\dev.pem",
    line: null,
    rule: "private-key",
    message: "PEM private key",
  },
  {
    kind: "risky_code",
    severity: "medium",
    confidence: "low",
    file: "server\\main.go",
    line: 88,
    rule: "insecure-tls",
    message: "TLS verification disabled",
  },
];

export const PROFILE_SUMMARY: ProjectProfileSummary = {
  project_type: "Web application",
  detected_stack: ["TypeScript", "React", "Go", "PostgreSQL"],
  risk_level: "medium",
  risk_reasons: ["Credentials file present in the source tree", "TLS verification disabled"],
  files: 20,
  folders: 9,
  total_size_bytes: 545_416,
};

export function historyRuns(nowUnix: number): HistoryEntry[] {
  const hour = 3600;
  return [0, 1, 2, 3].map((index) => {
    const started = nowUnix - (index + 1) * hour * 5;
    return {
      run_id: 40 - index,
      project_name: "orbit-shop",
      project_root: MOCK_PROJECT,
      started_at: started,
      started_at_utc:
        new Date(started * 1000).toISOString().replace("T", " ").slice(0, 19) + " UTC",
      successful: index !== 2,
      cancelled: index === 1,
      profile: "ai_full",
      safe_mode: "balanced",
      diff_mode: "all",
      files_copied: 14 - index,
      bytes_total: 98_000 - index * 3_000,
      tokens_est: 24_500,
      redacted_count: 2,
      result_path: `${MOCK_DESKTOP}\\orbit-shop_export_${40 - index}`,
    };
  });
}

const PROCESS_NAMES = [
  "System",
  "svchost.exe",
  "explorer.exe",
  "chrome.exe",
  "code.exe",
  "node.exe",
  "postgres.exe",
  "rust-analyzer.exe",
  "cargo.exe",
  "msedgewebview2.exe",
  "dwm.exe",
  "RuntimeBroker.exe",
  "docker.exe",
  "python.exe",
  "slack.exe",
];

const PROCESS_COUNT = 1_800;
const PORT_COUNT = 900;
const LISTEN_SHARE = 4;
const UDP_SHARE = 5;
const BYTES_PER_MB = 1_048_576;
const MAX_MEMORY_MB = 900;
const MAX_THREADS = 120;
const EPHEMERAL_BASE = 49_152;
const EPHEMERAL_SPAN = 16_000;
const WELL_KNOWN_PORTS = [80, 443, 135, 445, 3000, 5173, 5432, 6379, 8080, 9229];

function prng(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state * 1_103_515_245 + 12_345) % 2_147_483_648;
    return state / 2_147_483_648;
  };
}

export function mockProcesses(seed = 7): ProcessInfo[] {
  const next = prng(seed);
  return Array.from({ length: PROCESS_COUNT }, (_, index) => {
    const name = PROCESS_NAMES[index % PROCESS_NAMES.length] ?? "process.exe";
    const pid = index === 0 ? 4 : 100 + index * 4;
    return {
      pid,
      parent_pid: index === 0 ? null : 100 + Math.floor(next() * index) * 4,
      name,
      exe_path: index === 0 ? null : `C:\\Program Files\\${name.replace(".exe", "")}\\${name}`,
      memory_bytes: index % 37 === 0 ? null : Math.floor(next() * MAX_MEMORY_MB * BYTES_PER_MB),
      threads: index % 41 === 0 ? null : 1 + Math.floor(next() * MAX_THREADS),
    };
  });
}

export function mockPorts(processes: ProcessInfo[], seed = 11): PortInfo[] {
  const next = prng(seed);
  return Array.from({ length: PORT_COUNT }, (_, index) => {
    const owner = processes[Math.floor(next() * processes.length)];
    const udp = index % UDP_SHARE === 0;
    const listening = !udp && index % LISTEN_SHARE === 0;
    const wellKnown = WELL_KNOWN_PORTS[index % WELL_KNOWN_PORTS.length] ?? 80;
    const ipv6 = index % 7 === 0;
    return {
      protocol: udp ? "udp" : "tcp",
      ip_version: ipv6 ? 6 : 4,
      local_address: ipv6 ? "::" : listening ? "0.0.0.0" : "127.0.0.1",
      local_port:
        listening || udp ? wellKnown + index : EPHEMERAL_BASE + Math.floor(next() * EPHEMERAL_SPAN),
      remote_address: udp || listening ? null : "142.250.74.110",
      remote_port: udp || listening ? null : 443,
      state: udp ? null : listening ? "LISTEN" : index % 3 === 0 ? "TIME_WAIT" : "ESTABLISHED",
      pid: index % 29 === 0 ? null : (owner?.pid ?? null),
      process_name: index % 29 === 0 || index % 13 === 0 ? null : (owner?.name ?? null),
    };
  });
}
