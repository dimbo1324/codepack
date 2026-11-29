// Hand-written mirrors of the `serde`-serialized structs `apps/desktop/src-tauri` returns.
// Field names and casing match the Rust side exactly (snake_case), with no renaming layer.

export type ThemePreference = "light" | "dark" | "system";
export type Language = "ru" | "en";
export type ArchiveFormat = "zip" | "7z" | "rar";
export type SafetyMode = "full" | "balanced" | "safe";

export interface Config {
  schema_version: number;
  last_root: string;
  text_file_size_limit_enabled: boolean;
  max_text_file_mb: number;
  redact_secrets: boolean;
  keep_staging_folder: boolean;
  include_project_in_zip: boolean;
  extra_ignored_dirs: string[];
  export_profile: string;
  safe_export_mode: string;
  zip_part_limit_mb: number;
  diff_export_mode: string;
  archive_format: string;
  diff_base_ref: string;
  diff_target_ref: string;
  include_git_patch: boolean;
  custom_excluded_files: string[];
  custom_excluded_extensions: string[];
  always_include_files: string[];
  always_include_dirs: string[];
  incremental_export_enabled: boolean;
  developer_context: string;
  theme: ThemePreference;
  watch_enabled: boolean;
  watch_clipboard_auto_update: boolean;
  ui_zoom: number;
  language: Language;
  prompt_goals: string[];
  history_keep_last_n: number;
  token_budget: number;
  ai_handoff_agent: string;
  ai_handoff_question: string;
  ui_zoom_auto: boolean;
  ai_api_enabled: boolean;
  ai_api_provider: string;
  ai_api_model: string;
  ai_api_question: string;
  redaction_labels: boolean;
  strict_token_checksums: boolean;
  artifact_language: string;
  log_verbose: boolean;
  log_max_file_mb: number;
  log_retention_days: number;
  log_total_cap_mb: number;
}

export interface LocalAgentInfo {
  id: string;
  display_name: string;
  command: string;
}

/** Never carries the key: `key_stored` is answered without reading the secret. */
export interface AiApiStatus {
  provider: string;
  provider_display_name: string;
  enabled: boolean;
  key_stored: boolean;
  known_models: AiModelInfo[];
}

export interface AiModelInfo {
  id: string;
  display_name: string;
  context_tokens: number;
}

export interface AiSendPlan {
  provider: string;
  model: string;
  context_files: number;
  context_bytes: number;
  context_bytes_display: string;
  estimated_tokens: number;
  /** `null` means the bundle carries no scan — not that it is clean. */
  critical_findings: number | null;
  exceeds_context: boolean;
  refusal: string | null;
  overridable: boolean;
}

export interface AiAnswerResult {
  text: string;
  model: string;
  input_tokens: number | null;
  output_tokens: number | null;
  stopped_early: string | null;
  answer_file: string;
}

export interface AiFinishedEvent {
  run_id: string;
  answer: AiAnswerResult | null;
  error: string | null;
}

export interface HandoffResult {
  path: string;
  working_dir: string;
  command: string;
  agent_name: string;
}

export interface PresetInfo {
  name: string;
  description: string;
  export_profile: string;
  safe_export_mode: string;
}

export interface ProfileInfo {
  key: string;
  label: string;
}

export interface AppInfo {
  version: string;
  presets: PresetInfo[];
  profiles: ProfileInfo[];
  project_config_file_name: string;
  network_access: string;
}

export interface ProjectContext {
  root: string;
  config: Config;
  resolution: ResolutionTrace;
}

export interface ResolutionTrace {
  project_config: string | null;
  preset: string | null;
  profile: string | null;
}

export type FileStatus = "included" | "excluded" | "warning";

export interface TreeNode {
  name: string;
  path: string;
  is_dir: boolean;
  status: FileStatus;
  reason: string | null;
  severity: string | null;
  size: number | null;
  children: TreeNode[] | null;
}

export interface PreviewReport {
  project: string;
  profile: string;
  safe_mode: string;
  diff_mode: string;
  included_files: number;
  excluded_files: number;
  skipped_dirs: number;
  estimated_bytes: number;
  estimated_bytes_human: string;
  estimated_tokens: number;
  dropped_by_budget: number;
  sensitive_count: number;
  tree: TreeNode;
}

export type FindingKind = "sensitive_file" | "potential_secret" | "risky_code" | "partial_scan";

export interface Finding {
  kind: FindingKind;
  severity: string;
  confidence: string;
  file: string;
  line: number | null;
  rule: string;
  message: string;
}

export interface ScanSummary {
  sensitive_files: number;
  potential_secrets: number;
  risky_code: number;
  total_findings: number;
  critical: number;
}

export interface FileExplanation {
  file: string;
  profile: string;
  safe_mode: string;
  diff_mode: string;
  verdict: string;
  reason: string;
  group: string | null;
  severity: string | null;
  size: number | null;
  size_human: string | null;
  skipped_directory: string | null;
  exists_on_disk: boolean;
}

export interface ScanReport {
  project: string;
  safe_mode: string;
  scanned_files: number;
  summary: ScanSummary;
  findings: Finding[];
}

export interface ExportReport {
  run_id: number;
  project: string;
  profile: string;
  safe_mode: string;
  diff_mode: string;
  successful: boolean;
  cancelled: boolean;
  files_copied: number;
  files_skipped: number;
  errors: number;
  result_path: string | null;
  archives: string[];
  staging_dir: string;
  critical_findings: number;
}

export interface ExportProgressEvent {
  run_id: string;
  message: string | null;
  step: string | null;
  step_finished: boolean;
}

export interface ExportFinishedEvent {
  run_id: string;
  report: ExportReport | null;
  error: string | null;
}

export interface HistoryEntry {
  run_id: number;
  project_name: string;
  project_root: string;
  started_at: number;
  started_at_utc: string;
  successful: boolean;
  cancelled: boolean;
  profile: string | null;
  safe_mode: string | null;
  diff_mode: string | null;
  files_copied: number | null;
  bytes_total: number | null;
  tokens_est: number | null;
  redacted_count: number | null;
  result_path: string | null;
}

export interface HistoryReport {
  project: string | null;
  runs: HistoryEntry[];
}

export interface ProjectProfileSummary {
  project_type: string;
  detected_stack: string[];
  risk_level: string;
  risk_reasons: string[];
  files: number;
  folders: number;
  total_size_bytes: number;
}

/** Every command that can fail rejects with this shape, already redacted by the backend. */
export interface CommandError {
  message: string;
}

export type SanitizeOutcome =
  | "stripped_and_formatted"
  | "stripped_only_no_formatter_found"
  | "skipped_unsupported_language"
  | "skipped_sensitive_or_redacted"
  | "error";

export interface SanitizeSummary {
  total_files: number;
  stripped_and_formatted: number;
  stripped_only_no_formatter_found: number;
  skipped_unsupported_language: number;
  skipped_sensitive_or_redacted: number;
  errors: number;
}

export type SanitizeDetailKind =
  "formatted_by" | "no_formatter" | "unsupported_language" | "sensitive" | "error";

export interface SanitizeFileOutcome {
  path: string;
  outcome: SanitizeOutcome;
  detail_kind: SanitizeDetailKind;
  detail: string | null;
}

export interface SanitizeArchive {
  path: string;
  format: string;
  file_count: number;
  bytes: number;
}

export interface SanitizeReport {
  source: string;
  destination: string;
  safety_mode: string;
  archive: SanitizeArchive | null;
  summary: SanitizeSummary;
  files: SanitizeFileOutcome[];
}

export interface SanitizeFinishedEvent {
  run_id: string;
  report: SanitizeReport | null;
  error: string | null;
}

export interface WatchChangedEvent {
  changed_paths: string[];
  truncated: boolean;
}

export interface WatchDegradedEvent {
  directory: string | null;
}

export interface ArchiveCapabilities {
  rar_tool: string | null;
}

export type SingleFileFormat = "md" | "txt";
export type PathStyle = "relative" | "absolute";

export interface SingleFileProgressEvent {
  run_id: string;
  done: number;
  total: number;
}

export interface SingleFileFinishedEvent {
  run_id: string;
  ok: boolean;
  cancelled: boolean;
  error: string | null;
  output_path: string | null;
  files_written: number;
  skipped_binary: number;
  skipped_too_large: number;
  skipped_unreadable: number;
  excluded_by_plan: number;
  redacted_substitutions: number;
  output_bytes: number;
}

export interface ProcessInfo {
  pid: number;
  parent_pid: number | null;
  name: string;
  exe_path: string | null;
  memory_bytes: number | null;
  threads: number | null;
}

export type PortProtocol = "tcp" | "udp";

export interface PortInfo {
  protocol: PortProtocol;
  ip_version: 4 | 6;
  local_address: string;
  local_port: number;
  remote_address: string | null;
  remote_port: number | null;
  state: string | null;
  pid: number | null;
  process_name: string | null;
}

export interface SystemSnapshot {
  processes: ProcessInfo[];
  ports: PortInfo[];
  taken_at_unix: number;
}

export type DragDropPhase = "enter" | "leave" | "drop";
