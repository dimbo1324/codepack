// "Sterile copy": a standalone action with its own source folder (any folder, not
// necessarily the open project) and its own destination. No progress events exist; the
// backend reports only `sanitize:finished`.
import { create } from "zustand";

import { cancelSanitize, pickArchiveDestination, pickDirectory, startSanitize } from "@/api/client";
import type { ArchiveFormat, SafetyMode, SanitizeFinishedEvent, SanitizeReport } from "@/api/types";
import { DEFAULT_ARCHIVE_FORMAT, sterileDefaults } from "@/lib/exportForm";
import { replaceExtension } from "@/lib/paths";
import { createRunChannel, type RunEvent } from "@/lib/runChannel";
import { eventFailure } from "@/lib/commandErrors";
import { pushToast, reportError } from "@/store/toasts";

import { useSession } from "./session";

export interface SterileState {
  source: string | null;
  /** `null` means the default: a new folder on the Desktop named after the source. */
  destination: string | null;
  archiveEnabled: boolean;
  archivePath: string | null;
  format: ArchiveFormat;
  safetyMode: SafetyMode;
  running: boolean;
  result: SanitizeReport | null;
  error: string | null;
  errorCode: string | null;
}

const initial: SterileState = {
  source: null,
  destination: null,
  archiveEnabled: false,
  archivePath: null,
  format: DEFAULT_ARCHIVE_FORMAT,
  safetyMode: "safe",
  running: false,
  result: null,
  error: null,
  errorCode: null,
};

export const useSterile = create<SterileState>()(() => ({ ...initial }));

const channel = createRunChannel<RunEvent, SanitizeFinishedEvent>();

export function resetSterile(): void {
  channel.reset();
  useSterile.setState({ ...initial });
}

/** The destinations actually used: what the user chose, else the Desktop defaults. */
export function sterileTargets(state: SterileState, saveDir: string | null) {
  const defaults = saveDir ? sterileDefaults(saveDir, state.source, state.format) : null;
  return {
    destination: state.destination ?? defaults?.destination ?? null,
    archive: state.archivePath ?? defaults?.archive ?? null,
  };
}

export function setSterileSource(source: string): void {
  useSterile.setState({ source });
}

export async function chooseSterileSource(): Promise<void> {
  const chosen = await pickDirectory();
  if (chosen) setSterileSource(chosen);
}

export async function chooseSterileDestination(): Promise<void> {
  const chosen = await pickDirectory();
  if (chosen) useSterile.setState({ destination: chosen });
}

export async function chooseSterileArchive(): Promise<void> {
  const state = useSterile.getState();
  const current = sterileTargets(state, useSession.getState().saveDir).archive;
  const chosen = await pickArchiveDestination(current ?? `sterile.${state.format}`, state.format);
  if (chosen) useSterile.setState({ archivePath: chosen, archiveEnabled: true });
}

/** Keeps a chosen archive's extension in step with its container. */
export function setSterileFormat(format: ArchiveFormat): void {
  const { archivePath } = useSterile.getState();
  useSterile.setState({
    format,
    archivePath: archivePath ? replaceExtension(archivePath, format) : null,
  });
}

export function setSterileArchiveEnabled(archiveEnabled: boolean): void {
  useSterile.setState({ archiveEnabled });
}

export function setSterileSafety(safetyMode: SafetyMode): void {
  useSterile.setState({ safetyMode });
}

export function resetSterileDestinations(): void {
  useSterile.setState({ destination: null, archivePath: null });
}

function applyFinished(event: SanitizeFinishedEvent): void {
  useSterile.setState({
    running: false,
    result: event.report,
    error: event.error,
    errorCode: event.error_code ?? null,
  });
  const failure = eventFailure(event);
  if (failure) reportError("sterile.failed", failure);
  else pushToast("success", "sterile.finished");
}

export function receiveSanitizeFinished(event: SanitizeFinishedEvent): void {
  const accepted = channel.acceptFinal(event);
  if (accepted) applyFinished(accepted);
}

export async function startSterile(): Promise<void> {
  const state = useSterile.getState();
  const targets = sterileTargets(state, useSession.getState().saveDir);
  if (!state.source || !targets.destination || state.running) return;
  channel.begin();
  useSterile.setState({ running: true, result: null, error: null, errorCode: null });
  try {
    const runId = await startSanitize({
      sourceRoot: state.source,
      destinationRoot: targets.destination,
      safetyMode: state.safetyMode,
      archivePath: state.archiveEnabled ? targets.archive : null,
      archiveFormat: state.archiveEnabled ? state.format : null,
    });
    const adopted = channel.adopt(runId);
    if (adopted.final) applyFinished(adopted.final);
  } catch (error) {
    channel.reset();
    useSterile.setState({ running: false });
    reportError("sterile.startFailed", error);
  }
}

export async function cancelSterile(): Promise<void> {
  const runId = channel.runId;
  if (!runId) return;
  try {
    await cancelSanitize(runId);
  } catch (error) {
    reportError("sterile.cancelFailed", error);
  }
}
