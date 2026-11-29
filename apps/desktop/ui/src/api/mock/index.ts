// Dev-only browser backend. Loaded by `bootstrap.ts` behind `import.meta.env.DEV`, so it
// never reaches a production bundle; tests use it directly with per-command overrides.
import type { Transport, Unlisten } from "../transport";
import type { Config, DragDropPhase, SafetyMode, SingleFileFormat } from "../types";
import {
  APP_INFO,
  buildTree,
  countTree,
  defaultConfig,
  FINDINGS,
  historyRuns,
  MOCK_DESKTOP,
  MOCK_PROJECT,
  mockPorts,
  mockProcesses,
  PROFILE_SUMMARY,
} from "./fixtures";
import { createRunSimulator } from "./runs";

type Args = Record<string, unknown>;
export type MockHandler = (args: Args) => unknown;

export interface MockOptions {
  overrides?: Record<string, MockHandler>;
  /** Milliseconds between simulated progress events. */
  tickMs?: number;
  rarTool?: string | null;
  pickDirectory?: () => string | null;
  pickSaveFile?: (defaultPath: string) => string | null;
}

export interface MockTransport extends Transport {
  readonly calls: { command: string; args: Args }[];
  emit(event: string, payload: unknown): void;
  dragDrop(phase: DragDropPhase, paths: string[]): void;
}

const DEFAULT_TICK_MS = 140;
const TOKENS_PER_BYTE = 0.25;

function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

export function createMockTransport(options: MockOptions = {}): MockTransport {
  const listeners = new Map<string, Set<(payload: unknown) => void>>();
  const dropHandlers = new Set<(phase: DragDropPhase, paths: string[]) => void>();
  const calls: { command: string; args: Args }[] = [];
  let settings = defaultConfig();
  let keyStored = false;
  const processes = mockProcesses();
  const ports = mockPorts(processes);

  const emit = (event: string, payload: unknown) => {
    for (const handler of listeners.get(event) ?? []) handler(payload);
  };
  const runs = createRunSimulator(emit, options.tickMs ?? DEFAULT_TICK_MS);

  const aiStatus = () => ({
    provider: "anthropic",
    provider_display_name: "Anthropic",
    enabled: settings.ai_api_enabled,
    key_stored: keyStored,
    known_models: [
      { id: "model-large", display_name: "Large model", context_tokens: 200_000 },
      { id: "model-small", display_name: "Small model", context_tokens: 100_000 },
    ],
  });

  const handlers: Record<string, MockHandler> = {
    get_app_info: () => APP_INFO,
    load_global_settings: () => settings,
    save_global_settings: ({ config }) => {
      settings = config as Config;
    },
    export_global_settings: () => true,
    import_global_settings: () => settings,
    apply_preset: ({ config, presetName }) => {
      const preset = APP_INFO.presets.find((candidate) => candidate.name === presetName);
      if (!preset) throw { message: `Unknown preset: ${String(presetName)}` };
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
      config: { ...settings, last_root: path as string },
      resolution: { project_config: null, preset: null, profile: settings.export_profile },
    }),
    preview_project: ({ fileOverrides }) => {
      const tree = buildTree(fileOverrides as Record<string, boolean>);
      const counts = countTree(tree);
      return {
        project: MOCK_PROJECT,
        profile: settings.export_profile,
        safe_mode: settings.safe_export_mode,
        diff_mode: settings.diff_export_mode,
        included_files: counts.included,
        excluded_files: counts.excluded,
        skipped_dirs: 3,
        estimated_bytes: counts.bytes,
        estimated_bytes_human: `${(counts.bytes / 1024).toFixed(2)} KB`,
        estimated_tokens: Math.round(counts.bytes * TOKENS_PER_BYTE),
        dropped_by_budget: 0,
        sensitive_count: 3,
        tree,
      };
    },
    scan_project: () => ({
      project: MOCK_PROJECT,
      safe_mode: settings.safe_export_mode,
      scanned_files: 20,
      summary: {
        sensitive_files: 2,
        potential_secrets: 1,
        risky_code: 1,
        total_findings: FINDINGS.length,
        critical: 2,
      },
      findings: FINDINGS,
    }),
    explain_file: ({ file }) => ({
      file: file as string,
      profile: settings.export_profile,
      safe_mode: settings.safe_export_mode,
      diff_mode: "all",
      verdict: String(file).includes(".env") ? "excluded" : "included",
      reason: String(file).includes(".env")
        ? "Excluded by the safety mode: sensitive file name"
        : "Matched by the export profile",
      group: "source",
      severity: null,
      size: 1_204,
      size_human: "1.18 KB",
      skipped_directory: null,
      exists_on_disk: true,
    }),
    default_save_dir: () => MOCK_DESKTOP,
    archive_capabilities: () => ({
      rar_tool: options.rarTool === undefined ? null : options.rarTool,
    }),
    default_single_file_name: ({ projectRoot, format }) =>
      `${baseName(projectRoot as string)}_source.${format as SingleFileFormat}`,
    start_export: ({ outDir }) => runs.startExport(outDir as string),
    cancel_export: ({ runId }) => runs.cancel(runId as string),
    start_single_file_export: ({ outputPath, safetyMode }) =>
      runs.startSingleFile(outputPath as string, safetyMode as SafetyMode),
    cancel_single_file_export: ({ runId }) => runs.cancel(runId as string),
    start_sanitize: (args) => runs.startSanitize(args),
    cancel_sanitize: ({ runId }) => runs.cancel(runId as string),
    fetch_history: ({ projectRoot }) => ({
      project: (projectRoot as string | null) ?? null,
      runs: historyRuns(Math.floor(Date.now() / 1000)),
    }),
    read_project_profile: () => PROFILE_SUMMARY,
    open_dashboard: () => undefined,
    open_project_overview: () => undefined,
    open_onboarding_guide: () => undefined,
    open_review_checklist: () => undefined,
    start_watch: () => undefined,
    stop_watch: () => undefined,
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
    ai_api_ask: () => runs.startAsk(),
    ai_api_store_key: () => {
      keyStored = true;
      return aiStatus();
    },
    ai_api_clear_key: () => {
      keyStored = false;
      return aiStatus();
    },
    set_ui_zoom: () => undefined,
    startup_zoom: () => 1,
    monitor_zoom: () => 1,
    save_ui_zoom: () => undefined,
    system_snapshot: () => ({ processes, ports, taken_at_unix: Math.floor(Date.now() / 1000) }),
    list_processes: () => processes,
    list_ports: () => ports,
  };

  return {
    kind: "mock",
    calls,
    emit,
    dragDrop: (phase, paths) => {
      for (const handler of dropHandlers) handler(phase, paths);
    },
    async invoke<T>(command: string, args: Args = {}): Promise<T> {
      calls.push({ command, args });
      const handler = options.overrides?.[command] ?? handlers[command];
      if (!handler) throw { message: `The mock backend has no command named ${command}` };
      return (await handler(args)) as T;
    },
    async listen<T>(event: string, handler: (payload: T) => void): Promise<Unlisten> {
      const set = listeners.get(event) ?? new Set();
      const wrapped = handler as (payload: unknown) => void;
      set.add(wrapped);
      listeners.set(event, set);
      return () => set.delete(wrapped);
    },
    pickDirectory: async () => (options.pickDirectory ? options.pickDirectory() : MOCK_PROJECT),
    pickSaveFile: async ({ defaultPath }) =>
      options.pickSaveFile
        ? options.pickSaveFile(defaultPath)
        : `${MOCK_DESKTOP}\\${baseName(defaultPath)}`,
    pickOpenFile: async () => `${MOCK_DESKTOP}\\codepack-settings.json`,
    openPath: async () => undefined,
    revealPath: async () => undefined,
    onDragDrop: async (handler) => {
      dropHandlers.add(handler);
      return () => dropHandlers.delete(handler);
    },
    closeWindow: async () => false,
  };
}
