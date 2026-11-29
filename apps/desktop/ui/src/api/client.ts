// The single route from the frontend to the Rust backend. Components and stores call the
// named functions below; none of them reaches a Tauri command, plugin or event directly.
// The webview holds no filesystem permission: every file operation is a command here.
import { transport, type Unlisten } from "./transport";
import type {
  AiApiStatus,
  AiFinishedEvent,
  AiSendPlan,
  AppInfo,
  ArchiveCapabilities,
  Config,
  DragDropPhase,
  ExportFinishedEvent,
  ExportProgressEvent,
  FileExplanation,
  HandoffResult,
  HistoryReport,
  LocalAgentInfo,
  PathStyle,
  PortInfo,
  PreviewReport,
  ProcessInfo,
  ProjectContext,
  ProjectProfileSummary,
  SafetyMode,
  SanitizeFinishedEvent,
  ScanReport,
  SingleFileFinishedEvent,
  SingleFileFormat,
  SingleFileProgressEvent,
  SystemSnapshot,
  WatchChangedEvent,
  WatchDegradedEvent,
} from "./types";

export type { Unlisten } from "./transport";

const call = <T>(command: string, args?: Record<string, unknown>): Promise<T> =>
  transport().invoke<T>(command, args);

const on = <T>(event: string, handler: (payload: T) => void): Promise<Unlisten> =>
  transport().listen<T>(event, handler);

export const pickDirectory = (): Promise<string | null> => transport().pickDirectory();

export function pickArchiveDestination(
  defaultPath: string,
  extension: string,
): Promise<string | null> {
  return transport().pickSaveFile({
    defaultPath,
    filterName: `${extension.toUpperCase()} archive`,
    extensions: [extension],
  });
}

export function pickSingleFileDestination(
  defaultPath: string,
  format: SingleFileFormat,
): Promise<string | null> {
  return transport().pickSaveFile({
    defaultPath,
    filterName: format === "md" ? "Markdown" : "Text",
    extensions: [format],
  });
}

export function pickSettingsDestination(): Promise<string | null> {
  return transport().pickSaveFile({
    defaultPath: "codepack-settings.json",
    filterName: "Settings",
    extensions: ["json"],
  });
}

export function pickSettingsSource(): Promise<string | null> {
  return transport().pickOpenFile({ filterName: "Settings", extensions: ["json"] });
}

/** The webview receives only the dropped path; it still cannot read what is there. */
export function onWindowDragDrop(
  handler: (phase: DragDropPhase, paths: string[]) => void,
): Promise<Unlisten> {
  return transport().onDragDrop(handler);
}

export const closeAppWindow = (): Promise<boolean> => transport().closeWindow();
export const openResultLocation = (path: string): Promise<void> => transport().revealPath(path);
export const openFile = (path: string): Promise<void> => transport().openPath(path);

export const getAppInfo = (): Promise<AppInfo> => call("get_app_info");
export const loadGlobalSettings = (): Promise<Config> => call("load_global_settings");
export const saveGlobalSettings = (config: Config): Promise<void> =>
  call("save_global_settings", { config });

/** Resolves true when the machine-specific last-used folder was left out of the file. */
export const exportGlobalSettings = (path: string): Promise<boolean> =>
  call("export_global_settings", { path });
export const importGlobalSettings = (path: string): Promise<Config> =>
  call("import_global_settings", { path });

/** Presets and profiles are applied by the backend so the GUI and CLI cannot disagree. */
export const applyPreset = (config: Config, presetName: string): Promise<Config> =>
  call("apply_preset", { config, presetName });
export const applyProfile = (config: Config, profileName: string): Promise<Config> =>
  call("apply_profile", { config, profileName });

export const openProject = (path: string): Promise<ProjectContext> =>
  call("open_project", { path });

export const previewProject = (
  projectRoot: string,
  config: Config,
  fileOverrides: Record<string, boolean>,
): Promise<PreviewReport> => call("preview_project", { projectRoot, config, fileOverrides });

export const scanProject = (projectRoot: string, config: Config): Promise<ScanReport> =>
  call("scan_project", { projectRoot, config });

export const explainFile = (
  projectRoot: string,
  config: Config,
  file: string,
): Promise<FileExplanation> => call("explain_file", { projectRoot, config, file });

export const defaultSaveDir = (): Promise<string> => call("default_save_dir");
export const archiveCapabilities = (): Promise<ArchiveCapabilities> => call("archive_capabilities");

export const startExport = (
  projectRoot: string,
  outDir: string,
  config: Config,
  fileOverrides: Record<string, boolean>,
): Promise<string> => call("start_export", { projectRoot, outDir, config, fileOverrides });
export const cancelExport = (runId: string): Promise<void> => call("cancel_export", { runId });
export const onExportProgress = (handler: (event: ExportProgressEvent) => void) =>
  on("export:progress", handler);
export const onExportFinished = (handler: (event: ExportFinishedEvent) => void) =>
  on("export:finished", handler);

export const defaultSingleFileName = (
  projectRoot: string,
  format: SingleFileFormat,
): Promise<string> => call("default_single_file_name", { projectRoot, format });

export interface SingleFileRequest {
  projectRoot: string;
  outputPath: string;
  config: Config;
  format: SingleFileFormat;
  pathStyle: PathStyle;
  safetyMode: SafetyMode;
}

export const startSingleFileExport = (request: SingleFileRequest): Promise<string> =>
  call("start_single_file_export", { ...request });
export const cancelSingleFileExport = (runId: string): Promise<void> =>
  call("cancel_single_file_export", { runId });
export const onSingleFileProgress = (handler: (event: SingleFileProgressEvent) => void) =>
  on("onefile:progress", handler);
export const onSingleFileFinished = (handler: (event: SingleFileFinishedEvent) => void) =>
  on("onefile:finished", handler);

export const fetchHistory = (projectRoot: string | null, limit: number): Promise<HistoryReport> =>
  call("fetch_history", { projectRoot, limit });

export const readProjectProfile = (resultPath: string): Promise<ProjectProfileSummary> =>
  call("read_project_profile", { resultPath });

export const openDashboard = (resultPath: string): Promise<void> =>
  call("open_dashboard", { resultPath });
export const openProjectOverview = (resultPath: string): Promise<void> =>
  call("open_project_overview", { resultPath });
export const openOnboardingGuide = (resultPath: string): Promise<void> =>
  call("open_onboarding_guide", { resultPath });
export const openReviewChecklist = (resultPath: string): Promise<void> =>
  call("open_review_checklist", { resultPath });

export const startWatch = (projectRoot: string, config: Config): Promise<void> =>
  call("start_watch", { projectRoot, config });
export const stopWatch = (): Promise<void> => call("stop_watch");
export const onWatchChanged = (handler: (event: WatchChangedEvent) => void) =>
  on("watch:changed", handler);
export const onWatchDegraded = (handler: (event: WatchDegradedEvent) => void) =>
  on("watch:degraded", handler);

export interface SanitizeRequest {
  sourceRoot: string;
  destinationRoot: string;
  safetyMode: SafetyMode;
  archivePath: string | null;
  archiveFormat: string | null;
}

export const startSanitize = (request: SanitizeRequest): Promise<string> =>
  call("start_sanitize", { ...request });
export const cancelSanitize = (runId: string): Promise<void> => call("cancel_sanitize", { runId });
export const onSanitizeFinished = (handler: (event: SanitizeFinishedEvent) => void) =>
  on("sanitize:finished", handler);

export const listLocalAgents = (): Promise<LocalAgentInfo[]> => call("list_local_agents");

/** Writes `AI_HANDOFF.md` into the bundle; nothing is sent and nothing is launched. */
export const prepareHandoff = (
  resultPath: string,
  agentId: string,
  question: string,
): Promise<HandoffResult> => call("prepare_handoff", { resultPath, agentId, question });

export const aiApiStatus = (): Promise<AiApiStatus> => call("ai_api_status");
export const aiApiPlan = (resultPath: string, model: string | null): Promise<AiSendPlan> =>
  call("ai_api_plan", { resultPath, model });

/** `overrideCritical` must come from a separate, deliberate action of the user. */
export const aiApiAsk = (
  resultPath: string,
  question: string,
  model: string | null,
  overrideCritical: boolean,
): Promise<string> => call("ai_api_ask", { resultPath, question, model, overrideCritical });
export const aiApiStoreKey = (key: string): Promise<AiApiStatus> =>
  call("ai_api_store_key", { key });
export const aiApiClearKey = (): Promise<AiApiStatus> => call("ai_api_clear_key");
export const onAiFinished = (handler: (event: AiFinishedEvent) => void) =>
  on("ai:finished", handler);

export const setUiZoom = (factor: number): Promise<void> => call("set_ui_zoom", { factor });
export const startupZoom = (): Promise<number> => call("startup_zoom");
export const monitorZoom = (): Promise<number> => call("monitor_zoom");
export const saveUiZoom = (factor: number, auto = false): Promise<void> =>
  call("save_ui_zoom", { factor, auto });

export const systemSnapshot = (): Promise<SystemSnapshot> => call("system_snapshot");
export const listProcesses = (): Promise<ProcessInfo[]> => call("list_processes");
export const listPorts = (): Promise<PortInfo[]> => call("list_ports");
