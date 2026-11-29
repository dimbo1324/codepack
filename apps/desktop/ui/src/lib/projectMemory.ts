// What homedeck remembers about each project, as pure rules: how many, in which order,
// and what is accepted back from storage.
import type {
  ArchiveFormat,
  PathStyle,
  SafetyMode,
  SingleFileFormat,
  SingleFileScope,
} from "@/api/types";

import { ARCHIVE_FORMATS } from "./exportForm";
import { isSplitPreset } from "./singleFile";

export const MAX_REMEMBERED_PROJECTS = 20;

export interface ProjectSettings {
  format: SingleFileFormat;
  pathStyle: PathStyle;
  safetyMode: SafetyMode;
  scope: SingleFileScope;
  splitMaxTokens: number | null;
  /** `null` means the default save directory. */
  singleFileDir: string | null;
  archiveDir: string | null;
  /** `null` leaves the project's own configuration in charge. */
  archiveFormat: ArchiveFormat | null;
}

export interface RememberedProject extends ProjectSettings {
  path: string;
}

export const DEFAULT_PROJECT_SETTINGS: ProjectSettings = {
  format: "md",
  pathStyle: "relative",
  safetyMode: "balanced",
  scope: "all",
  splitMaxTokens: null,
  singleFileDir: null,
  archiveDir: null,
  archiveFormat: null,
};

export function settingsFor(
  projects: readonly RememberedProject[],
  path: string | null,
): ProjectSettings {
  const found = path === null ? undefined : projects.find((project) => project.path === path);
  if (!found) return { ...DEFAULT_PROJECT_SETTINGS };
  return {
    format: found.format,
    pathStyle: found.pathStyle,
    safetyMode: found.safetyMode,
    scope: found.scope,
    splitMaxTokens: found.splitMaxTokens,
    singleFileDir: found.singleFileDir,
    archiveDir: found.archiveDir,
    archiveFormat: found.archiveFormat,
  };
}

/** Most recently changed first; the oldest falls off past the limit. */
export function rememberSettings(
  projects: readonly RememberedProject[],
  path: string,
  patch: Partial<ProjectSettings>,
): RememberedProject[] {
  const next = { path, ...settingsFor(projects, path), ...patch };
  return [next, ...projects.filter((project) => project.path !== path)].slice(
    0,
    MAX_REMEMBERED_PROJECTS,
  );
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function pick<T>(allowed: ReadonlyArray<T>, value: unknown, fallback: T): T {
  return allowed.includes(value as T) ? (value as T) : fallback;
}

const folder = (value: unknown) => (typeof value === "string" && value.length > 0 ? value : null);

export function sanitizeProjects(raw: unknown): RememberedProject[] {
  if (!Array.isArray(raw)) return [];
  const seen = new Set<string>();
  const projects: RememberedProject[] = [];
  const defaults = DEFAULT_PROJECT_SETTINGS;
  for (const entry of raw) {
    if (projects.length >= MAX_REMEMBERED_PROJECTS) break;
    if (!isRecord(entry)) continue;
    const path = entry.path;
    if (typeof path !== "string" || path.length === 0 || seen.has(path)) continue;
    seen.add(path);
    projects.push({
      path,
      format: pick<SingleFileFormat>(["md", "txt"], entry.format, defaults.format),
      pathStyle: pick<PathStyle>(["relative", "absolute"], entry.pathStyle, defaults.pathStyle),
      safetyMode: pick<SafetyMode>(
        ["full", "balanced", "safe"],
        entry.safetyMode,
        defaults.safetyMode,
      ),
      scope: pick<SingleFileScope>(
        ["all", "uncommitted", "last_export"],
        entry.scope,
        defaults.scope,
      ),
      splitMaxTokens: isSplitPreset(entry.splitMaxTokens) ? entry.splitMaxTokens : null,
      singleFileDir: folder(entry.singleFileDir),
      archiveDir: folder(entry.archiveDir),
      archiveFormat: pick<ArchiveFormat | null>(ARCHIVE_FORMATS, entry.archiveFormat, null),
    });
  }
  return projects;
}
