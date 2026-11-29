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

export interface ProjectProfileSummary {
  project_type: string;
  detected_stack: string[];
  risk_level: string;
  risk_reasons: string[];
  files: number;
  folders: number;
  total_size_bytes: number;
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
