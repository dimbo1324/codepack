// Form rules for the Export and Sterile copy slides: what may be chosen, what blocks a
// start, and which destination is suggested by default. The backend still validates
// everything again; this is the part the interface needs to say "why not" up front.
import type { ArchiveFormat, SingleFileFormat } from "@/api/types";
import type { TranslationKey } from "@/i18n/translate";

import { baseName, joinPath, replaceExtension } from "./paths";

export const ARCHIVE_FORMATS: ReadonlyArray<ArchiveFormat> = ["zip", "7z", "rar"];
export const DEFAULT_ARCHIVE_FORMAT: ArchiveFormat = "zip";

export interface ArchiveFormatOption {
  value: ArchiveFormat;
  labelKey: TranslationKey;
  hintKey: TranslationKey;
  disabled: boolean;
}

/** RAR is listed even when unavailable — disabled, with the reason — so its absence is
 * explained instead of silent. */
export function archiveFormatOptions(rarTool: string | null): ArchiveFormatOption[] {
  return [
    {
      value: "zip",
      labelKey: "archive.format.zip",
      hintKey: "archive.format.hint.zip",
      disabled: false,
    },
    {
      value: "7z",
      labelKey: "archive.format.sevenZip",
      hintKey: "archive.format.hint.sevenZip",
      disabled: false,
    },
    {
      value: "rar",
      labelKey: "archive.format.rar",
      hintKey: rarTool ? "archive.format.hint.rar" : "archive.format.rar.unavailable",
      disabled: rarTool === null,
    },
  ];
}

export function asArchiveFormat(value: string): ArchiveFormat {
  return ARCHIVE_FORMATS.includes(value as ArchiveFormat)
    ? (value as ArchiveFormat)
    : DEFAULT_ARCHIVE_FORMAT;
}

/** A stored `rar` choice on a machine without a RAR tool falls back to the default rather
 * than leaving the form pointing at a disabled option. */
export function effectiveArchiveFormat(value: string, rarTool: string | null): ArchiveFormat {
  const format = asArchiveFormat(value);
  return format === "rar" && rarTool === null ? DEFAULT_ARCHIVE_FORMAT : format;
}

export type FormIssue =
  "export.issue.project" | "export.issue.destination" | "export.issue.rar" | "export.issue.running";

export interface ArchiveFormState {
  hasProject: boolean;
  outDir: string | null;
  format: ArchiveFormat;
  rarTool: string | null;
  busy: boolean;
}

export function archiveFormIssues(state: ArchiveFormState): FormIssue[] {
  const issues: FormIssue[] = [];
  if (!state.hasProject) issues.push("export.issue.project");
  if (!state.outDir?.trim()) issues.push("export.issue.destination");
  if (state.format === "rar" && state.rarTool === null) issues.push("export.issue.rar");
  if (state.busy) issues.push("export.issue.running");
  return issues;
}

export interface SingleFileFormState {
  hasProject: boolean;
  outputPath: string | null;
  busy: boolean;
}

export function singleFileFormIssues(state: SingleFileFormState): FormIssue[] {
  const issues: FormIssue[] = [];
  if (!state.hasProject) issues.push("export.issue.project");
  if (!state.outputPath?.trim()) issues.push("export.issue.destination");
  if (state.busy) issues.push("export.issue.running");
  return issues;
}

export interface SingleFileTarget {
  path: string;
  custom: boolean;
}

/**
 * Where the single file goes after the format changes. A path the user chose keeps its
 * folder and name and only swaps the extension; the default is recomputed from the save
 * directory and the backend's suggested name.
 */
export function singleFileTarget(
  current: SingleFileTarget | null,
  saveDir: string,
  defaultName: string,
  format: SingleFileFormat,
): SingleFileTarget {
  if (current?.custom) return { path: replaceExtension(current.path, format), custom: true };
  return { path: joinPath(saveDir, defaultName), custom: false };
}

export interface SterileDefaults {
  destination: string;
  archive: string;
}

const STERILE_SUFFIX = "-sterile";
const FALLBACK_LEAF = "sterile-copy";

/** A new folder beside, never inside, anything else on the Desktop. */
export function sterileDefaults(
  saveDir: string,
  source: string | null,
  format: ArchiveFormat,
): SterileDefaults {
  const leaf = source ? baseName(source) || FALLBACK_LEAF : FALLBACK_LEAF;
  const name = `${leaf}${STERILE_SUFFIX}`;
  return {
    destination: joinPath(saveDir, name),
    archive: joinPath(saveDir, `${name}.${format}`),
  };
}

export interface SterileFormState {
  source: string | null;
  destination: string | null;
  archiveEnabled: boolean;
  archivePath: string | null;
  format: ArchiveFormat;
  rarTool: string | null;
  busy: boolean;
}

export type SterileIssue = "sterile.source.missing" | FormIssue;

export function sterileFormIssues(state: SterileFormState): SterileIssue[] {
  const issues: SterileIssue[] = [];
  if (!state.source?.trim()) issues.push("sterile.source.missing");
  if (!state.destination?.trim()) issues.push("export.issue.destination");
  if (state.archiveEnabled) {
    if (!state.archivePath?.trim()) issues.push("export.issue.destination");
    if (state.format === "rar" && state.rarTool === null) issues.push("export.issue.rar");
  }
  if (state.busy) issues.push("export.issue.running");
  return [...new Set(issues)];
}
