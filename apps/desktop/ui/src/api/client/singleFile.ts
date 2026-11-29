import type {
  ClipboardExport,
  Config,
  SingleFileFinishedEvent,
  SingleFileFormat,
  SingleFileOptions,
  SingleFilePlan,
  SingleFileProgressEvent,
} from "../types";
import { call, on } from "./core";

export const defaultSingleFileName = (
  projectRoot: string,
  format: SingleFileFormat,
): Promise<string> => call("default_single_file_name", { projectRoot, format });

export interface SingleFileJob {
  projectRoot: string;
  config: Config;
  options: SingleFileOptions;
}

export const planSingleFile = (job: SingleFileJob): Promise<SingleFilePlan> =>
  call("plan_single_file", { ...job });
export const startSingleFileExport = (
  job: SingleFileJob & { outputPath: string },
): Promise<string> => call("start_single_file_export", { ...job });
export const copySingleFile = (job: SingleFileJob): Promise<ClipboardExport> =>
  call("copy_single_file", { ...job });
export const cancelSingleFileExport = (runId: string): Promise<void> =>
  call("cancel_single_file_export", { runId });
export const onSingleFileProgress = (handler: (event: SingleFileProgressEvent) => void) =>
  on("onefile:progress", handler);
export const onSingleFileFinished = (handler: (event: SingleFileFinishedEvent) => void) =>
  on("onefile:finished", handler);
