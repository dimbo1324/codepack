import type { DiskFinishedEvent, DiskProgressEvent, VolumeInfo } from "../types";
import { call, on } from "./core";

export const listVolumes = (): Promise<VolumeInfo[]> => call("list_volumes");
export const startDiskScan = (root: string): Promise<string> => call("start_disk_scan", { root });
export const cancelDiskScan = (runId: string): Promise<void> => call("cancel_disk_scan", { runId });
export const onDiskProgress = (handler: (event: DiskProgressEvent) => void) =>
  on("disk:progress", handler);
export const onDiskFinished = (handler: (event: DiskFinishedEvent) => void) =>
  on("disk:finished", handler);
