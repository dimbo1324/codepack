import type {
  ArchiveCapabilities,
  Config,
  ExportFinishedEvent,
  ExportProgressEvent,
  FileExplanation,
  PreviewReport,
  ProjectProfileSummary,
  SafetyMode,
  SanitizeFinishedEvent,
  ScanReport,
  WatchChangedEvent,
  WatchDegradedEvent,
} from "../types";
import { call, on } from "./core";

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
