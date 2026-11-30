// The archive export: a background run reporting through `export:progress` and
// `export:finished`. Events are folded in here, from listeners registered at the app
// root, so progress keeps accumulating while the user looks at another slide.
import { create } from "zustand";

import { cancelExport, startExport } from "@/api/client";
import type { ExportFinishedEvent, ExportProgressEvent, ExportReport } from "@/api/types";
import { parseStep, PIPELINE_STEP_COUNT } from "@/lib/pipeline";
import { createRunChannel } from "@/lib/runChannel";
import { navigate } from "@/store/navigation";
import { eventFailure } from "@/lib/commandErrors";
import { pushToast, reportError } from "@/store/toasts";

import { projectSettings, rememberForProject, useSession } from "./session";

export const LOG_LIMIT = 5000;

export interface ArchiveRunState {
  /** `null` means "the default save directory". */
  outDir: string | null;
  running: boolean;
  cancelling: boolean;
  log: string[];
  logDropped: number;
  result: ExportReport | null;
  error: string | null;
  startedAt: number | null;
  finishedAt: number | null;
  stepsDone: number;
  stepCurrent: number | null;
  stepTotal: number;
}

const idle = {
  running: false,
  cancelling: false,
  log: [] as string[],
  logDropped: 0,
  result: null,
  error: null,
  startedAt: null,
  finishedAt: null,
  stepsDone: 0,
  stepCurrent: null,
  stepTotal: PIPELINE_STEP_COUNT,
};

export const useArchiveRun = create<ArchiveRunState>()(() => ({ outDir: null, ...idle }));

const channel = createRunChannel<ExportProgressEvent, ExportFinishedEvent>();

export function resetArchiveRun(): void {
  channel.reset();
  useArchiveRun.setState({ outDir: null, ...idle });
}

export function setArchiveOutDir(outDir: string | null): void {
  useArchiveRun.setState({ outDir });
  rememberForProject({ archiveDir: outDir });
}

useSession.subscribe((state, previous) => {
  if (state.project === previous.project) return;
  const { archiveDir } = projectSettings(state.project?.root ?? null);
  useArchiveRun.setState({ outDir: archiveDir });
});

export function archiveDestination(): string | null {
  return useArchiveRun.getState().outDir ?? useSession.getState().saveDir;
}

function applyProgress(event: ExportProgressEvent): void {
  useArchiveRun.setState((state) => {
    let { log, logDropped } = state;
    if (event.message) {
      const next = [...log, event.message];
      if (next.length > LOG_LIMIT) {
        logDropped += next.length - LOG_LIMIT;
        log = next.slice(next.length - LOG_LIMIT);
      } else {
        log = next;
      }
    }
    const parsed = parseStep(event.step);
    if (!parsed) return { log, logDropped };
    if (event.step_finished) {
      return {
        log,
        logDropped,
        stepTotal: parsed.total,
        stepsDone: Math.max(state.stepsDone, parsed.ordinal),
        stepCurrent: state.stepCurrent === parsed.ordinal ? null : state.stepCurrent,
      };
    }
    return { log, logDropped, stepTotal: parsed.total, stepCurrent: parsed.ordinal };
  });
}

export function receiveArchiveProgress(event: ExportProgressEvent): void {
  for (const accepted of channel.accept(event)) applyProgress(accepted);
}

function applyFinished(event: ExportFinishedEvent): void {
  useArchiveRun.setState({
    running: false,
    cancelling: false,
    finishedAt: Date.now(),
    result: event.report,
    error: event.error,
    stepCurrent: null,
  });
  const failure = eventFailure(event);
  if (failure) {
    reportError("export.failed", failure);
  } else if (event.report) {
    pushToast(
      event.report.successful ? "success" : "warning",
      event.report.cancelled ? "export.cancelled" : "export.finished",
    );
    navigate("pack", "result");
  }
}

export function receiveArchiveFinished(event: ExportFinishedEvent): void {
  const accepted = channel.acceptFinal(event);
  if (accepted) applyFinished(accepted);
}

export async function startArchiveExport(): Promise<void> {
  const { project, config, overrides } = useSession.getState();
  const outDir = archiveDestination();
  if (!project || !config || !outDir || useArchiveRun.getState().running) return;
  channel.begin();
  useArchiveRun.setState({ ...idle, running: true, startedAt: Date.now() });
  try {
    const runId = await startExport(project.root, outDir, config, { ...overrides });
    const adopted = channel.adopt(runId);
    for (const event of adopted.progress) applyProgress(event);
    if (adopted.final) applyFinished(adopted.final);
  } catch (error) {
    channel.reset();
    useArchiveRun.setState({ running: false, startedAt: null });
    reportError("export.startFailed", error);
  }
}

/** The run stays live until the pipeline reaches its next cancellation check; the bundle
 * still describes what was collected. */
export async function cancelArchiveExport(): Promise<void> {
  const runId = channel.runId;
  if (!runId) return;
  useArchiveRun.setState({ cancelling: true });
  try {
    await cancelExport(runId);
  } catch (error) {
    useArchiveRun.setState({ cancelling: false });
    reportError("export.cancelFailed", error);
  }
}
