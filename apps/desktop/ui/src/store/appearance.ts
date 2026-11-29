import type { Language, ThemePreference } from "@/api/types";

import { updateConfig } from "./pack/session";
import { usePreferences } from "./preferences";

/** The top bar and the Settings slide both change these; both also write the session
 * config, so "Save as my defaults" stores what is actually on screen. */
export function chooseTheme(theme: ThemePreference): void {
  usePreferences.getState().setTheme(theme);
  updateConfig({ theme });
}

export function chooseLanguage(language: Language): void {
  usePreferences.getState().setLanguage(language);
  updateConfig({ language });
}
