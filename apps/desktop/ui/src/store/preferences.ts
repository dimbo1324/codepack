import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";

import type { Language, ThemePreference } from "@/api/types";
import {
  type ProjectSettings,
  type RememberedProject,
  rememberSettings,
  sanitizeProjects,
} from "@/lib/projectMemory";

export type ExportMode = "archive" | "single";

export interface Preferences {
  theme: ThemePreference;
  language: Language;
  /** True once theme and language were adopted from the stored settings file. */
  seededFromSettings: boolean;
  activeModule: string;
  slideByModule: Record<string, string>;
  consentVersion: number;
  systemAutoRefresh: boolean;
  exportMode: ExportMode;
  /** Per-project choices, most recently changed first. */
  projects: RememberedProject[];
}

export interface PreferenceActions {
  setTheme(theme: ThemePreference): void;
  setLanguage(language: Language): void;
  seedFromSettings(theme: ThemePreference, language: Language): void;
  setActiveModule(moduleId: string): void;
  setSlide(moduleId: string, slideId: string): void;
  navigate(moduleId: string, slideId: string): void;
  acceptConsent(version: number): void;
  setSystemAutoRefresh(enabled: boolean): void;
  setExportMode(mode: ExportMode): void;
  rememberProject(path: string, patch: Partial<ProjectSettings>): void;
}

export const PREFERENCES_STORAGE_KEY = "homedeck.ui.preferences.v1";

export const DEFAULT_PREFERENCES: Preferences = {
  theme: "system",
  language: "en",
  seededFromSettings: false,
  activeModule: "pack",
  slideByModule: {},
  consentVersion: 0,
  systemAutoRefresh: false,
  exportMode: "archive",
  projects: [],
};

const THEMES: ReadonlyArray<ThemePreference> = ["light", "dark", "system"];
const LANGUAGES: ReadonlyArray<Language> = ["en", "ru"];

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function pick<T>(allowed: ReadonlyArray<T>, value: unknown, fallback: T): T {
  return allowed.includes(value as T) ? (value as T) : fallback;
}

function sanitizeSlides(value: unknown): Record<string, string> {
  if (!isRecord(value)) return {};
  const slides: Record<string, string> = {};
  for (const [moduleId, slideId] of Object.entries(value)) {
    if (typeof slideId === "string" && slideId.length > 0) slides[moduleId] = slideId;
  }
  return slides;
}

/** Anything read back from storage is untrusted: a hand-edited or older value must not
 * be able to put the interface into a state its own controls cannot produce. */
export function sanitizePreferences(raw: unknown): Preferences {
  if (!isRecord(raw)) return { ...DEFAULT_PREFERENCES, slideByModule: {}, projects: [] };
  const defaults = DEFAULT_PREFERENCES;
  const consent = raw.consentVersion;
  return {
    theme: pick(THEMES, raw.theme, defaults.theme),
    language: pick(LANGUAGES, raw.language, defaults.language),
    seededFromSettings: raw.seededFromSettings === true,
    activeModule:
      typeof raw.activeModule === "string" && raw.activeModule.length > 0
        ? raw.activeModule
        : defaults.activeModule,
    slideByModule: sanitizeSlides(raw.slideByModule),
    consentVersion:
      typeof consent === "number" && Number.isInteger(consent) && consent >= 0 ? consent : 0,
    systemAutoRefresh: raw.systemAutoRefresh === true,
    exportMode: pick<ExportMode>(["archive", "single"], raw.exportMode, defaults.exportMode),
    projects: sanitizeProjects(raw.projects),
  };
}

export const usePreferences = create<Preferences & PreferenceActions>()(
  persist(
    (set) => ({
      ...DEFAULT_PREFERENCES,
      setTheme: (theme) => set({ theme }),
      setLanguage: (language) => set({ language }),
      seedFromSettings: (theme, language) =>
        set((state) =>
          state.seededFromSettings ? state : { theme, language, seededFromSettings: true },
        ),
      setActiveModule: (activeModule) => set({ activeModule }),
      setSlide: (moduleId, slideId) =>
        set((state) => ({ slideByModule: { ...state.slideByModule, [moduleId]: slideId } })),
      navigate: (moduleId, slideId) =>
        set((state) => ({
          activeModule: moduleId,
          slideByModule: { ...state.slideByModule, [moduleId]: slideId },
        })),
      acceptConsent: (version) => set({ consentVersion: version }),
      setSystemAutoRefresh: (systemAutoRefresh) => set({ systemAutoRefresh }),
      setExportMode: (exportMode) => set({ exportMode }),
      rememberProject: (path, patch) =>
        set((state) => ({ projects: rememberSettings(state.projects, path, patch) })),
    }),
    {
      name: PREFERENCES_STORAGE_KEY,
      storage: createJSONStorage(() => localStorage),
      partialize: (state): Preferences => ({
        theme: state.theme,
        language: state.language,
        seededFromSettings: state.seededFromSettings,
        activeModule: state.activeModule,
        slideByModule: state.slideByModule,
        consentVersion: state.consentVersion,
        systemAutoRefresh: state.systemAutoRefresh,
        exportMode: state.exportMode,
        projects: state.projects,
      }),
      merge: (persisted, current) => ({ ...current, ...sanitizePreferences(persisted) }),
    },
  ),
);
