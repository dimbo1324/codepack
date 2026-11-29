// The Pack module's shared session: the open project, the config this session uses, the
// per-file overrides, and the last preview and scan. One store, because later slides read
// decisions made on earlier ones.
import { create } from "zustand";

import {
  archiveCapabilities,
  defaultSaveDir,
  openProject,
  previewProject,
  scanProject,
  startWatch,
  stopWatch,
} from "@/api/client";
import type {
  ArchiveCapabilities,
  ArchiveFormat,
  Config,
  PreviewReport,
  ProjectContext,
  ScanReport,
} from "@/api/types";
import { type ProjectSettings, settingsFor } from "@/lib/projectMemory";
import { applyOverride } from "@/lib/tree";
import { navigate } from "@/store/navigation";
import { usePreferences } from "@/store/preferences";
import { reportError } from "@/store/toasts";

export interface SessionState {
  project: ProjectContext | null;
  /** `project.config` as loaded, then whatever the slides change. Written to the global
   * settings file only when the user explicitly saves. */
  config: Config | null;
  overrides: Record<string, boolean>;
  opening: boolean;
  preview: PreviewReport | null;
  previewLoading: boolean;
  previewStamp: string | null;
  scan: ScanReport | null;
  scanLoading: boolean;
  watchActive: boolean;
  watchChangedPaths: string[];
  saveDir: string | null;
  capabilities: ArchiveCapabilities | null;
}

const initial: SessionState = {
  project: null,
  config: null,
  overrides: {},
  opening: false,
  preview: null,
  previewLoading: false,
  previewStamp: null,
  scan: null,
  scanLoading: false,
  watchActive: false,
  watchChangedPaths: [],
  saveDir: null,
  capabilities: null,
};

export const useSession = create<SessionState>()(() => ({ ...initial }));

export function resetSession(): void {
  useSession.setState({ ...initial });
}

/** A fingerprint of the settings a plan depends on. Over-reporting staleness is the safe
 * direction: the cost is one extra rebuild, not a wrong file list. */
export function previewStamp(config: Config, overrides: Record<string, boolean>): string {
  return JSON.stringify([
    config.export_profile,
    config.safe_export_mode,
    config.diff_export_mode,
    config.diff_base_ref,
    config.diff_target_ref,
    config.token_budget,
    config.custom_excluded_files,
    config.custom_excluded_extensions,
    config.extra_ignored_dirs,
    config.always_include_files,
    config.always_include_dirs,
    Object.entries(overrides).sort(),
  ]);
}

export function isPreviewStale(state: SessionState): boolean {
  if (!state.preview || !state.config) return false;
  return state.previewStamp !== previewStamp(state.config, state.overrides);
}

export function updateConfig(patch: Partial<Config>): void {
  const config = useSession.getState().config;
  if (config) useSession.setState({ config: { ...config, ...patch } });
}

export function replaceConfig(config: Config): void {
  useSession.setState({ config });
}

/** What is remembered about the open project, or the defaults. */
export function projectSettings(root: string | null): ProjectSettings {
  return settingsFor(usePreferences.getState().projects, root);
}

/** Records a choice against the open project, so it comes back when it is reopened. */
export function rememberForProject(patch: Partial<ProjectSettings>): void {
  const root = useSession.getState().project?.root;
  if (root) usePreferences.getState().rememberProject(root, patch);
}

export function chooseArchiveFormat(format: ArchiveFormat): void {
  updateConfig({ archive_format: format });
  rememberForProject({ archiveFormat: format });
}

export function setOverride(path: string, include: boolean | null): void {
  useSession.setState((state) => ({ overrides: applyOverride(state.overrides, path, include) }));
}

export function clearOverrides(): void {
  useSession.setState({ overrides: {} });
}

export async function loadEnvironment(): Promise<void> {
  const [saveDir, capabilities] = await Promise.all([
    defaultSaveDir().catch(() => null),
    archiveCapabilities().catch(() => ({ rar_tool: null })),
  ]);
  useSession.setState({ saveDir, capabilities });
}

/** Both routes — the picker and a dropped folder — go through here so they behave and
 * fail identically. */
export async function openProjectAt(path: string): Promise<boolean> {
  useSession.setState({ opening: true });
  try {
    const context = await openProject(path);
    if (useSession.getState().watchActive) {
      // A watcher belongs to the project that started it.
      await stopWatch().catch(() => undefined);
    }
    const { archiveFormat } = projectSettings(context.root);
    useSession.setState({
      ...initial,
      saveDir: useSession.getState().saveDir,
      capabilities: useSession.getState().capabilities,
      project: context,
      config: archiveFormat ? { ...context.config, archive_format: archiveFormat } : context.config,
    });
    navigate("pack", "settings");
    return true;
  } catch (error) {
    reportError("project.openFailed", error);
    return false;
  } finally {
    useSession.setState({ opening: false });
  }
}

export async function runPreview(): Promise<void> {
  const { project, config, overrides } = useSession.getState();
  if (!project || !config) return;
  useSession.setState({ previewLoading: true });
  const frozen = { ...overrides };
  try {
    const preview = await previewProject(project.root, config, frozen);
    useSession.setState({ preview, previewStamp: previewStamp(config, frozen) });
  } catch (error) {
    reportError("preview.failed", error);
  } finally {
    useSession.setState({ previewLoading: false });
  }
}

export async function runScan(): Promise<void> {
  const { project, config } = useSession.getState();
  if (!project || !config) return;
  useSession.setState({ scanLoading: true });
  try {
    useSession.setState({ scan: await scanProject(project.root, config) });
  } catch (error) {
    reportError("security.scanFailed", error);
  } finally {
    useSession.setState({ scanLoading: false });
  }
}

/** Watch mode is a running background task, not a stored flag. */
export async function setWatch(enabled: boolean): Promise<void> {
  const { project, config } = useSession.getState();
  if (!project || !config) return;
  updateConfig({ watch_enabled: enabled });
  try {
    if (enabled) {
      await startWatch(project.root, { ...config, watch_enabled: true });
      useSession.setState({ watchActive: true });
    } else {
      await stopWatch();
      useSession.setState({ watchActive: false, watchChangedPaths: [] });
    }
  } catch (error) {
    updateConfig({ watch_enabled: false });
    useSession.setState({ watchActive: false });
    reportError("watch.failed", error);
  }
}
