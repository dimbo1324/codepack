import { useEffect, useSyncExternalStore } from "react";

import { MODULES } from "@/modules/registry";
import { resolveActive } from "@/modules/resolve";
import { applyAppearance, type ResolvedTheme, resolveTheme } from "@/lib/theme";
import { usePreferences } from "@/store/preferences";

const DARK_QUERY = "(prefers-color-scheme: dark)";

function subscribe(onChange: () => void): () => void {
  const media = window.matchMedia(DARK_QUERY);
  media.addEventListener("change", onChange);
  return () => media.removeEventListener("change", onChange);
}

const systemPrefersDark = () => window.matchMedia(DARK_QUERY).matches;

/** Applies theme, language and the active module's palette to `<html>`, following the
 * OS theme live while the preference is "system". */
export function useAppearance(): ResolvedTheme {
  const preference = usePreferences((state) => state.theme);
  const language = usePreferences((state) => state.language);
  const activeModule = usePreferences((state) => state.activeModule);
  const slideByModule = usePreferences((state) => state.slideByModule);
  const systemDark = useSyncExternalStore(subscribe, systemPrefersDark);
  const resolved = resolveTheme(preference, systemDark);
  const { module } = resolveActive(MODULES, activeModule, slideByModule);

  useEffect(() => {
    applyAppearance(document.documentElement, resolved, module.id, module.hue);
  }, [resolved, module.id, module.hue]);

  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  return resolved;
}
