import type { ThemePreference } from "@/api/types";

export type ResolvedTheme = "light" | "dark";

export const THEME_ORDER: ReadonlyArray<ThemePreference> = ["light", "dark", "system"];

export function resolveTheme(
  preference: ThemePreference,
  systemPrefersDark: boolean,
): ResolvedTheme {
  if (preference === "system") return systemPrefersDark ? "dark" : "light";
  return preference;
}

/** Each theme shows the logo drawn for its own background. */
export function logoFor(theme: ResolvedTheme): string {
  return theme === "dark" ? "/brand/logo-dark.png" : "/brand/logo-light.png";
}

export function nextTheme(preference: ThemePreference): ThemePreference {
  const index = THEME_ORDER.indexOf(preference);
  return THEME_ORDER[(index + 1) % THEME_ORDER.length] ?? "system";
}

/**
 * The per-module palette shift. Every themed colour is an `oklch()` of `--module-hue`, so
 * moving the hue a few degrees retints accent, surfaces and background together while
 * keeping lightness — and therefore contrast — exactly where the theme put it.
 */
export function applyAppearance(
  root: HTMLElement,
  theme: ResolvedTheme,
  moduleId: string,
  hue: number,
): void {
  root.dataset.theme = theme;
  root.dataset.module = moduleId;
  root.style.setProperty("--module-hue", String(hue));
  root.style.colorScheme = theme;
}
