// The Disk module: volumes, and one folder scan at a time reporting through
// `disk:progress` and `disk:finished`. Reports of the folders drilled into are kept as a
// trail, so going back up costs nothing. Nothing here deletes.
import { create } from "zustand";

import { cancelDiskScan, listVolumes, pickDirectory, startDiskScan } from "@/api/client";
import type { DiskFinishedEvent, DiskProgressEvent, DiskReport, VolumeInfo } from "@/api/types";
import { createRunChannel } from "@/lib/runChannel";
import { eventFailure } from "@/lib/commandErrors";
import { pushToast, reportError } from "@/store/toasts";

export interface DiskStep {
  report: DiskReport;
  /** The scan was stopped before it finished, so the figures are incomplete. */
  partial: boolean;
}

export interface DiskState {
  volumes: VolumeInfo[];
  volumesLoading: boolean;
  volumesLoaded: boolean;
  running: boolean;
  cancelling: boolean;
  filesSeen: number;
  /** The folder being scanned, or the one the last attempt was about. */
  scanRoot: string | null;
  /** Outermost first; the last one is on screen. */
  trail: DiskStep[];
  cancelled: boolean;
  error: string | null;
  errorCode: string | null;
}

const initial: DiskState = {
  volumes: [],
  volumesLoading: false,
  volumesLoaded: false,
  running: false,
  cancelling: false,
  filesSeen: 0,
  scanRoot: null,
  trail: [],
  cancelled: false,
  error: null,
  errorCode: null,
};

export const useDisk = create<DiskState>()(() => ({ ...initial }));

const channel = createRunChannel<DiskProgressEvent, DiskFinishedEvent>();
/** Whether the running scan extends the trail or replaces it. */
let drilling = false;

export function resetDisk(): void {
  channel.reset();
  drilling = false;
  useDisk.setState({ ...initial });
}

export const currentStep = (state: DiskState): DiskStep | null => state.trail.at(-1) ?? null;
export const currentReport = (state: DiskState): DiskReport | null =>
  currentStep(state)?.report ?? null;

export async function loadVolumes(): Promise<void> {
  if (useDisk.getState().volumesLoading) return;
  useDisk.setState({ volumesLoading: true });
  try {
    useDisk.setState({ volumes: await listVolumes(), volumesLoaded: true });
  } catch (error) {
    useDisk.setState({ volumesLoaded: true });
    reportError("disk.volumes.failed", error);
  } finally {
    useDisk.setState({ volumesLoading: false });
  }
}

function applyProgress(event: DiskProgressEvent): void {
  useDisk.setState({ filesSeen: event.files_seen });
}

function applyFinished(event: DiskFinishedEvent): void {
  const step = event.report ? { report: event.report, partial: event.cancelled } : null;
  useDisk.setState((state) => ({
    running: false,
    cancelling: false,
    cancelled: event.cancelled,
    error: event.error,
    errorCode: event.error_code ?? null,
    trail: step ? (drilling ? [...state.trail, step] : [step]) : state.trail,
  }));
  const failure = eventFailure(event);
  if (failure) reportError("disk.scan.failed", failure);
  else if (event.cancelled) pushToast("warning", "disk.scan.cancelled");
}

export function receiveDiskProgress(event: DiskProgressEvent): void {
  for (const accepted of channel.accept(event)) applyProgress(accepted);
}

export function receiveDiskFinished(event: DiskFinishedEvent): void {
  const accepted = channel.acceptFinal(event);
  if (accepted) applyFinished(accepted);
}

async function scan(root: string, drill: boolean): Promise<void> {
  if (useDisk.getState().running) return;
  drilling = drill;
  channel.begin();
  useDisk.setState({
    running: true,
    cancelling: false,
    cancelled: false,
    error: null,
    errorCode: null,
    filesSeen: 0,
    scanRoot: root,
  });
  try {
    const runId = await startDiskScan(root);
    const adopted = channel.adopt(runId);
    for (const event of adopted.progress) applyProgress(event);
    if (adopted.final) applyFinished(adopted.final);
  } catch (error) {
    channel.reset();
    useDisk.setState({ running: false });
    reportError("disk.scan.failed", error);
  }
}

export const scanFolder = (root: string) => scan(root, false);
export const drillInto = (root: string) => scan(root, true);

export async function chooseAndScan(): Promise<void> {
  const chosen = await pickDirectory();
  if (chosen) await scanFolder(chosen);
}

/** Back to a folder already scanned on the way down. */
export function showTrail(index: number): void {
  if (useDisk.getState().running) return;
  useDisk.setState((state) => ({
    trail: state.trail.slice(0, index + 1),
    cancelled: false,
    error: null,
    errorCode: null,
  }));
}

export async function cancelScan(): Promise<void> {
  const runId = channel.runId;
  if (!runId) return;
  useDisk.setState({ cancelling: true });
  try {
    await cancelDiskScan(runId);
  } catch (error) {
    useDisk.setState({ cancelling: false });
    reportError("disk.scan.cancelFailed", error);
  }
}
