// The single-file export: its settings, its destination and the background run reporting
// through `onefile:progress` and `onefile:finished`. The plan preview and the clipboard
// live in `singleFilePlan.ts`.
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
  SingleFileOptions,
  SingleFileProgressEvent,
  SingleFileScope,
} from "@/api/types";
import { singleFileTarget, type SingleFileTarget } from "@/lib/exportForm";
import { dirName } from "@/lib/paths";
import type { ProjectSettings } from "@/lib/projectMemory";
import { createRunChannel } from "@/lib/runChannel";
import { eventFailure } from "@/lib/commandErrors";
import { pushToast, reportError } from "@/store/toasts";

import { projectSettings, rememberForProject, useSession } from "./session";

export interface SingleFileState {
  format: SingleFileFormat;
  pathStyle: PathStyle;
  safetyMode: SafetyMode;
  includeTree: boolean;
  scope: SingleFileScope;
  splitMaxTokens: number | null;
  /** Per-file choices for this project: `false` leaves a planned file out. */
  overrides: Record<string, boolean>;
  /** The destination folder remembered for this project; `null` means the default. */
  folder: string | null;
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

/** Everything that belongs to one project, as it is before that project says otherwise. */
function projectState(root: string | null) {
  const remembered = projectSettings(root);
  return {
    format: remembered.format,
    pathStyle: remembered.pathStyle,
    safetyMode: remembered.safetyMode,
    scope: remembered.scope,
    splitMaxTokens: remembered.splitMaxTokens,
    folder: remembered.singleFileDir,
    includeTree: false,
    overrides: {},
    target: null,
  };
}

export const useSingleFile = create<SingleFileState>()(() => ({
  ...projectState(null),
  ...idleRun,
}));

const channel = createRunChannel<SingleFileProgressEvent, SingleFileFinishedEvent>();

export function resetSingleFile(): void {
  channel.reset();
  useSingleFile.setState({ ...projectState(null), ...idleRun });
}

useSession.subscribe((state, previous) => {
  if (state.project === previous.project) return;
  const restored = projectState(state.project?.root ?? null);
  // A run still writing keeps its progress; a finished result belongs to the old project.
  useSingleFile.setState(useSingleFile.getState().running ? restored : { ...restored, ...idleRun });
});

export function singleFileOptions(state: SingleFileState): SingleFileOptions {
  return {
    format: state.format,
    path_style: state.pathStyle,
    safety_mode: state.safetyMode,
    include_tree: state.includeTree,
    split_max_tokens: state.splitMaxTokens,
    scope: state.scope,
    file_overrides: { ...state.overrides },
  };
}

/** Recomputes the destination for the current project and format. A path the user chose
 * survives and only changes extension. */
export async function refreshSingleFileTarget(): Promise<void> {
  const { project, saveDir } = useSession.getState();
  const { format, target, folder } = useSingleFile.getState();
  const directory = folder ?? saveDir;
  if (!project || !directory) return;
  if (target?.custom) {
    useSingleFile.setState({ target: singleFileTarget(target, directory, "", format) });
    return;
  }
  try {
    const name = await defaultSingleFileName(project.root, format);
    // The project may have changed while the name was being asked for.
    if (useSession.getState().project !== project) return;
    useSingleFile.setState({ target: singleFileTarget(null, directory, name, format) });
  } catch (error) {
    reportError("onefile.failed", error);
  }
}

type Remembered = Pick<
  ProjectSettings,
  "format" | "pathStyle" | "safetyMode" | "scope" | "splitMaxTokens"
>;

function choose(patch: Partial<Remembered>): void {
  useSingleFile.setState(patch);
  rememberForProject(patch);
}

export function setSingleFileFormat(format: SingleFileFormat): Promise<void> {
  choose({ format });
  return refreshSingleFileTarget();
}

export const setSingleFilePathStyle = (pathStyle: PathStyle) => choose({ pathStyle });
export const setSingleFileSafety = (safetyMode: SafetyMode) => choose({ safetyMode });
export const setSingleFileScope = (scope: SingleFileScope) => choose({ scope });
export const setSingleFileSplit = (splitMaxTokens: number | null) => choose({ splitMaxTokens });

export function setSingleFileTree(includeTree: boolean): void {
  useSingleFile.setState({ includeTree });
}

export async function chooseSingleFileTarget(): Promise<void> {
  const { format, target } = useSingleFile.getState();
  const chosen = await pickSingleFileDestination(target?.path ?? `homedeck.${format}`, format);
  if (!chosen) return;
  const folder = dirName(chosen) || null;
  useSingleFile.setState({ target: { path: chosen, custom: true }, folder });
  rememberForProject({ singleFileDir: folder });
}

export function resetSingleFileTarget(): Promise<void> {
  useSingleFile.setState({ target: null, folder: null });
  rememberForProject({ singleFileDir: null });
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
  const failure = eventFailure(event);
  if (failure) reportError("onefile.failed", failure);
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
      options: singleFileOptions(state),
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
