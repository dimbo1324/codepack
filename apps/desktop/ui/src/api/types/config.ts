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
  open_folder_after_save: boolean;
  log_max_file_mb: number;
  log_retention_days: number;
  log_total_cap_mb: number;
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

/** Every command that can fail rejects with this shape, already redacted by the backend. */
export interface CommandError {
  message: string;
  /** A stable id for a refusal or well-known failure; see `lib/commandErrors.ts`. */
  code?: string;
}

export type DragDropPhase = "enter" | "leave" | "drop";
