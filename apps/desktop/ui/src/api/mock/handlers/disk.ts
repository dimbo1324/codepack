import type { DiskFinishedEvent } from "../../types";
import type { MockContext, MockHandlers } from "../context";
import { diskReport, VOLUMES } from "../fixtures";

const SCAN_STEPS = 12;
const FILES_PER_STEP = 17_877;

export function diskHandlers({ emit, tickMs }: MockContext): MockHandlers {
  let sequence = 0;
  const cancelled = new Set<string>();

  const start = (root: string): string => {
    const runId = `disk-${++sequence}`;
    let step = 0;
    const finish = (wasCancelled: boolean) => {
      const event: DiskFinishedEvent = {
        run_id: runId,
        ok: !wasCancelled,
        cancelled: wasCancelled,
        error: null,
        report: wasCancelled ? null : diskReport(root),
      };
      emit("disk:finished", event);
    };
    const tick = () => {
      if (cancelled.has(runId)) return finish(true);
      if (step >= SCAN_STEPS) return finish(false);
      step += 1;
      emit("disk:progress", { run_id: runId, files_seen: step * FILES_PER_STEP });
      setTimeout(tick, tickMs);
    };
    setTimeout(tick, tickMs);
    return runId;
  };

  return {
    list_volumes: () => VOLUMES,
    start_disk_scan: ({ root }) => start(root as string),
    cancel_disk_scan: ({ runId }) => {
      cancelled.add(runId as string);
    },
  };
}
