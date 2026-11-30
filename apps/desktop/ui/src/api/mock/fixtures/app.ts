import type { AppInfo, Config } from "../../types";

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
    export_profile: "full",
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
    open_folder_after_save: true,
    log_max_file_mb: 10,
    log_retention_days: 14,
    log_total_cap_mb: 100,
  };
}

export const APP_INFO: AppInfo = {
  version: "2.3.0-mock",
  presets: [
    {
      name: "Claude Code",
      description: "Full context, safe mode",
      export_profile: "ai_review",
      safe_export_mode: "safe",
    },
    {
      name: "ChatGPT",
      description: "Compact overview, safe mode",
      export_profile: "quick",
      safe_export_mode: "safe",
    },
    {
      name: "Code Review",
      description: "A full snapshot with the Git patch",
      export_profile: "ai_review",
      safe_export_mode: "balanced",
    },
  ],
  profiles: [
    { key: "quick", label: "Quick" },
    { key: "full", label: "Full" },
    { key: "ai_review", label: "AI review" },
    { key: "security", label: "Security" },
    { key: "minimal", label: "Minimal" },
  ],
  project_config_file_name: ".homedeck.toml",
  network_access: "none",
};
