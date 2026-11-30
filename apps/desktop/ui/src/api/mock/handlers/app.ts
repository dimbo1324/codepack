import type { Config } from "../../types";
import type { MockContext, MockHandlers } from "../context";
import { APP_INFO } from "../fixtures";

export function appHandlers({ settings }: MockContext): MockHandlers {
  let keyStored = false;
  const aiStatus = () => ({
    provider: "anthropic",
    provider_display_name: "Anthropic",
    enabled: settings.current.ai_api_enabled,
    key_stored: keyStored,
    known_models: [
      { id: "model-large", display_name: "Large model", context_tokens: 200_000 },
      { id: "model-small", display_name: "Small model", context_tokens: 100_000 },
    ],
  });

  return {
    get_app_info: () => APP_INFO,
    load_global_settings: () => settings.current,
    save_global_settings: ({ config }) => {
      settings.current = config as Config;
    },
    export_global_settings: () => true,
    import_global_settings: () => settings.current,
    apply_preset: ({ config, presetName }) => {
      const preset = APP_INFO.presets.find((candidate) => candidate.name === presetName);
      if (!preset)
        throw { code: "unknown_preset", message: `Unknown preset: ${String(presetName)}` };
      return {
        ...(config as Config),
        export_profile: preset.export_profile,
        safe_export_mode: preset.safe_export_mode,
      };
    },
    apply_profile: ({ config, profileName }) => ({
      ...(config as Config),
      export_profile: profileName as string,
    }),
    open_project: ({ path }) => ({
      root: path as string,
      config: { ...settings.current, last_root: path as string },
      resolution: { project_config: null, preset: null, profile: settings.current.export_profile },
    }),
    set_ui_zoom: () => undefined,
    startup_zoom: () => 1,
    monitor_zoom: () => 1,
    save_ui_zoom: () => undefined,
    ai_api_status: aiStatus,
    ai_api_plan: ({ model }) => ({
      provider: "Anthropic",
      model: (model as string | null) ?? "model-large",
      context_files: 6,
      context_bytes: 81_920,
      context_bytes_display: "80.00 KB",
      estimated_tokens: 20_480,
      critical_findings: 0,
      exceeds_context: false,
      refusal: null,
      overridable: false,
    }),
    ai_api_store_key: () => {
      keyStored = true;
      return aiStatus();
    },
    ai_api_clear_key: () => {
      keyStored = false;
      return aiStatus();
    },
    list_local_agents: () => [
      { id: "claude", display_name: "Claude Code", command: "claude" },
      { id: "codex", display_name: "Codex CLI", command: "codex" },
    ],
    prepare_handoff: ({ resultPath, agentId }) => ({
      path: `${resultPath as string}\\AI_HANDOFF.md`,
      working_dir: resultPath as string,
      command: `${agentId as string} "Read AI_HANDOFF.md and follow it"`,
      agent_name: agentId as string,
    }),
  };
}
