// The single-file export: the whole project source written into one Markdown or text
// file, reported through `onefile:progress` and `onefile:finished`.
import { create } from "zustand";

import {
  cancelSingleFileExport,
  defaultSingleFileName,
  pickSingleFileDestination,
  startSingleFileExport,
} from "@/api/client";
import type {
  PathStyle,
  SafetyMode,
  SingleFileFinishedEvent,
  SingleFileFormat,
  SingleFileProgressEvent,
} from "@/api/types";
import { singleFileTarget, type SingleFileTarget } from "@/lib/exportForm";
import { createRunChannel } from "@/lib/runChannel";
import { pushToast, reportError } from "@/store/toasts";

import { useSession } from "./session";

export interface SingleFileState {
  format: SingleFileFormat;
  pathStyle: PathStyle;
  safetyMode: SafetyMode;
  target: SingleFileTarget | null;
  running: boolean;
  cancelling: boolean;
  done: number;
  total: number;
  result: SingleFileFinishedEvent | null;
}

const idleRun = {
  running: false,
  cancelling: false,
  done: 0,
  total: 0,
  result: null,
};

export const useSingleFile = create<SingleFileState>()(() => ({
  format: "md",
  pathStyle: "relative",
  safetyMode: "balanced",
  target: null,
  ...idleRun,
}));

const channel = createRunChannel<SingleFileProgressEvent, SingleFileFinishedEvent>();

export function resetSingleFile(): void {
  channel.reset();
  useSingleFile.setState({
    format: "md",
    pathStyle: "relative",
    safetyMode: "balanced",
    target: null,
    ...idleRun,
  });
}

/** Recomputes the destination for the current project and format. A path the user chose
 * survives and only changes extension. */
export async function refreshSingleFileTarget(): Promise<void> {
  const { project, saveDir } = useSession.getState();
  const { format, target } = useSingleFile.getState();
  if (!project || !saveDir) return;
  if (target?.custom) {
    useSingleFile.setState({ target: singleFileTarget(target, saveDir, "", format) });
    return;
  }
  try {
    const name = await defaultSingleFileName(project.root, format);
    useSingleFile.setState({ target: singleFileTarget(null, saveDir, name, format) });
  } catch (error) {
    reportError("onefile.failed", error);
  }
}

export function setSingleFileFormat(format: SingleFileFormat): Promise<void> {
  useSingleFile.setState({ format });
  return refreshSingleFileTarget();
}

export function setSingleFilePathStyle(pathStyle: PathStyle): void {
  useSingleFile.setState({ pathStyle });
}

export function setSingleFileSafety(safetyMode: SafetyMode): void {
  useSingleFile.setState({ safetyMode });
}

export async function chooseSingleFileTarget(): Promise<void> {
  const { format, target } = useSingleFile.getState();
  const chosen = await pickSingleFileDestination(target?.path ?? `codepack.${format}`, format);
  if (chosen) useSingleFile.setState({ target: { path: chosen, custom: true } });
}

export function resetSingleFileTarget(): Promise<void> {
  useSingleFile.setState({ target: null });
  return refreshSingleFileTarget();
}

function applyProgress(event: SingleFileProgressEvent): void {
  useSingleFile.setState({ done: event.done, total: event.total });
}

export function receiveSingleFileProgress(event: SingleFileProgressEvent): void {
  for (const accepted of channel.accept(event)) applyProgress(accepted);
}

function applyFinished(event: SingleFileFinishedEvent): void {
  useSingleFile.setState({ running: false, cancelling: false, result: event });
  if (event.error) pushToast("danger", "onefile.failed", { detail: event.error });
  else if (event.cancelled) pushToast("warning", "onefile.cancelled");
  else pushToast("success", "onefile.finished", { detail: event.output_path ?? undefined });
}

export function receiveSingleFileFinished(event: SingleFileFinishedEvent): void {
  const accepted = channel.acceptFinal(event);
  if (accepted) applyFinished(accepted);
}

export async function startSingleFile(): Promise<void> {
  const { project, config } = useSession.getState();
  const state = useSingleFile.getState();
  if (!project || !config || !state.target || state.running) return;
  channel.begin();
  useSingleFile.setState({ ...idleRun, running: true });
  try {
    const runId = await startSingleFileExport({
      projectRoot: project.root,
      outputPath: state.target.path,
      config,
      format: state.format,
      pathStyle: state.pathStyle,
      safetyMode: state.safetyMode,
    });
    const adopted = channel.adopt(runId);
    for (const event of adopted.progress) applyProgress(event);
    if (adopted.final) applyFinished(adopted.final);
  } catch (error) {
    channel.reset();
    useSingleFile.setState({ running: false });
    reportError("onefile.failed", error);
  }
}

export async function cancelSingleFile(): Promise<void> {
  const runId = channel.runId;
  if (!runId) return;
  useSingleFile.setState({ cancelling: true });
  try {
    await cancelSingleFileExport(runId);
  } catch (error) {
    useSingleFile.setState({ cancelling: false });
    reportError("export.cancelFailed", error);
  }
}
