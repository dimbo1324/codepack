export type InventoryOs = "windows" | "macos" | "linux";

export type InventoryGroup =
  | "system"
  | "hardware"
  | "storage"
  | "network"
  | "devices"
  | "power"
  | "accounts"
  | "software"
  | "developer"
  | "browsers"
  | "personalization"
  | "security"
  | "events"
  | "data";

export type InventoryAdminNeed = "no" | "partial" | "required";

export type InventoryStatus =
  "ok" | "partial" | "failed" | "timed_out" | "skipped" | "unavailable" | "cancelled";

/** `continue_without_admin` is asked only when not elevated; `include_secrets` always. */
export type InventoryQuestionId = "continue_without_admin" | "include_secrets";

export interface InventoryQuestion {
  id: InventoryQuestionId;
  prompt: string;
  default_answer: boolean;
  /** How long to wait for an answer before taking the default. */
  timeout_secs: number;
}

export interface InventoryPlannedSection {
  id: string;
  title: string;
  group: InventoryGroup;
  /** `false` when this OS has no equivalent; `note` says why. */
  available: boolean;
  admin: InventoryAdminNeed;
  note: string | null;
}

export interface InventoryPlan {
  os: InventoryOs;
  elevated: boolean;
  default_destination: string | null;
  questions: InventoryQuestion[];
  sections: InventoryPlannedSection[];
}

/** Every field is optional: the engine fills in the defaults. */
export interface InventoryOptions {
  destination?: string | null;
  continue_without_admin?: boolean;
  include_secrets?: boolean;
  /** Section ids; empty or absent means every section. */
  sections?: string[];
  section_timeout_secs?: number | null;
  section_timeouts?: Record<string, number>;
  max_file_bytes?: number;
  max_section_copy_bytes?: number;
}

export interface InventorySection {
  index: number;
  id: string;
  title: string;
  group: InventoryGroup;
  status: InventoryStatus;
  reason: string | null;
  duration_ms: number;
  /** Relative to the result folder. */
  file: string;
  artifacts: string[];
  /** Names only, below `SECRETS/`. */
  secret_files: string[];
}

export interface InventoryCounts {
  ok: number;
  partial: number;
  failed: number;
  timed_out: number;
  skipped: number;
  unavailable: number;
  cancelled: number;
}

export interface InventoryReport {
  schema_version: number;
  tool_version: string;
  host: string;
  os: InventoryOs;
  arch: string;
  elevated: boolean;
  include_secrets: boolean;
  /** The result folder, without a `\\?\` prefix. */
  folder: string;
  started_at: string;
  started_at_unix: number;
  finished_at: string;
  finished_at_unix: number;
  duration_ms: number;
  cancelled: boolean;
  counts: InventoryCounts;
  total_bytes: number;
  sections: InventorySection[];
}

export interface InventoryProgressEvent {
  run_id: string;
  /** 1-based. */
  index: number;
  total: number;
  id: string;
  title: string;
  phase: "started" | "finished";
  status: InventoryStatus | null;
}

/** `result` is present exactly when `ok`; a cancelled run is `ok` with `cancelled` set. */
export interface InventoryFinishedEvent {
  run_id: string;
  ok: boolean;
  cancelled: boolean;
  error: string | null;
  error_code?: string | null;
  result: InventoryReport | null;
}
