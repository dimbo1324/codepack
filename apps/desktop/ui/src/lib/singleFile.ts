// The single-file export's options and plan as the interface shapes them. What actually
// goes into the file is decided by the backend from these options.
import type { Config, PlannedFile, SingleFileOptions } from "@/api/types";

export const CONTEXT_WINDOW_32K = 32_000;
export const CONTEXT_WINDOW_128K = 128_000;
export const CONTEXT_WINDOW_200K = 200_000;
export const CONTEXT_WINDOW_1M = 1_000_000;

/** Part sizes offered for splitting, named after common model context windows. */
export const SPLIT_PRESETS = [
  { tokens: CONTEXT_WINDOW_32K, label: "32k" },
  { tokens: CONTEXT_WINDOW_128K, label: "128k" },
  { tokens: CONTEXT_WINDOW_200K, label: "200k" },
  { tokens: CONTEXT_WINDOW_1M, label: "1M" },
] as const;

export function isSplitPreset(tokens: unknown): tokens is number {
  return SPLIT_PRESETS.some((preset) => preset.tokens === tokens);
}

/** Settings that change only the window or an archive, never a single file's contents. */
const UNRELATED_SETTINGS = new Set<keyof Config>([
  "theme",
  "language",
  "ui_zoom",
  "ui_zoom_auto",
  "archive_format",
  "watch_enabled",
  "watch_clipboard_auto_update",
]);

/** A fingerprint of everything a plan depends on. Over-reporting staleness is the safe
 * direction: the cost is one extra rebuild, not a wrong file list. */
export function planStamp(root: string, config: Config, options: SingleFileOptions): string {
  const settings = (Object.keys(config) as (keyof Config)[])
    .filter((key) => !UNRELATED_SETTINGS.has(key))
    .sort()
    .map((key) => [key, config[key]]);
  return JSON.stringify([
    root,
    settings,
    options.format,
    options.path_style,
    options.safety_mode,
    options.include_tree,
    options.split_max_tokens,
    options.scope,
    Object.entries(options.file_overrides).sort(([a], [b]) => a.localeCompare(b)),
  ]);
}

export interface PlanRow {
  path: string;
  /** `null` when the file was excluded before any plan reported its size. */
  sizeBytes: number | null;
  tokens: number | null;
  selected: boolean;
}

/** The planned files plus those the user unticked, which a rebuilt plan no longer lists
 * but which must stay on screen to be ticked again. Ordered by path, so a row keeps its
 * place across rebuilds. */
export function planRows(
  files: readonly PlannedFile[],
  known: ReadonlyMap<string, PlannedFile>,
  overrides: Readonly<Record<string, boolean>>,
): PlanRow[] {
  const rows = new Map<string, PlanRow>();
  for (const file of files) {
    rows.set(file.relative_path, {
      path: file.relative_path,
      sizeBytes: file.size_bytes,
      tokens: file.tokens,
      selected: overrides[file.relative_path] !== false,
    });
  }
  for (const [path, include] of Object.entries(overrides)) {
    if (include || rows.has(path)) continue;
    const file = known.get(path);
    rows.set(path, {
      path,
      sizeBytes: file?.size_bytes ?? null,
      tokens: file?.tokens ?? null,
      selected: false,
    });
  }
  return [...rows.values()].sort((a, b) => a.path.localeCompare(b.path));
}

export function selectedTotals(rows: readonly PlanRow[]): { files: number; tokens: number } {
  let files = 0;
  let tokens = 0;
  for (const row of rows) {
    if (!row.selected) continue;
    files += 1;
    tokens += row.tokens ?? 0;
  }
  return { files, tokens };
}
