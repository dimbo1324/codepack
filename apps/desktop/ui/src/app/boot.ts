import { getAppInfo, loadGlobalSettings } from "@/api/client";
import { loadEnvironment, replaceConfig } from "@/store/pack/session";
import { usePreferences } from "@/store/preferences";
import { useShell } from "@/store/shell";
import { errorMessage } from "@/store/toasts";
import { initZoom } from "@/store/zoom";

export type BootResult = { ok: true } | { ok: false; error: string };

/**
 * Loads what every slide needs before the workspace renders: app info, the stored
 * settings (which seed theme and language on the very first run), the default save
 * directory and archive capabilities. A failing zoom or environment probe must not stop
 * the app from opening.
 */
export async function boot(): Promise<BootResult> {
  try {
    const [info, settings] = await Promise.all([getAppInfo(), loadGlobalSettings()]);
    useShell.setState({ appInfo: info });
    usePreferences.getState().seedFromSettings(settings.theme, settings.language);
    replaceConfig(settings);
    await loadEnvironment();
    void initZoom(settings.ui_zoom_auto).catch(() => undefined);
    return { ok: true };
  } catch (error) {
    return { ok: false, error: errorMessage(error) };
  }
}
