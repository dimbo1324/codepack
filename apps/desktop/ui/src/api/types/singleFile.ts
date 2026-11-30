import type { SafetyMode } from "./config";

export type SingleFileFormat = "md" | "txt";

export type PathStyle = "relative" | "absolute";

export type SingleFileScope = "all" | "uncommitted" | "last_export";

export interface SingleFileOptions {
  format: SingleFileFormat;
  path_style: PathStyle;
  safety_mode: SafetyMode;
  include_tree: boolean;
  /** `null` writes one file; otherwise parts of at most this many estimated tokens. */
  split_max_tokens: number | null;
  scope: SingleFileScope;
  /** Relative path to forced include (`true`) or forced exclude (`false`). */
  file_overrides: Record<string, boolean>;
}

export interface PlannedFile {
  relative_path: string;
  size_bytes: number;
  tokens: number;
}

export interface SingleFilePlan {
  files: PlannedFile[];
  total_bytes: number;
  estimated_tokens: number;
  parts: number;
  skipped_binary: number;
  skipped_too_large: number;
  skipped_unreadable: number;
  excluded_by_plan: number;
  warnings: string[];
}

export interface ClipboardExport {
  text: string;
  bytes: number;
  estimated_tokens: number;
}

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
  error_code?: string | null;
  output_path: string | null;
  /** Every written part, in order. */
  output_paths: string[];
  files_written: number;
  skipped_binary: number;
  skipped_too_large: number;
  skipped_unreadable: number;
  excluded_by_plan: number;
  redacted_substitutions: number;
  output_bytes: number;
  estimated_tokens: number;
}
