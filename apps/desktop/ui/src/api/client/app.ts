import type { AppInfo, Config, ProjectContext } from "../types";
import { call } from "./core";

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

export const setUiZoom = (factor: number): Promise<void> => call("set_ui_zoom", { factor });
export const startupZoom = (): Promise<number> => call("startup_zoom");
export const monitorZoom = (): Promise<number> => call("monitor_zoom");
export const saveUiZoom = (factor: number, auto = false): Promise<void> =>
  call("save_ui_zoom", { factor, auto });
