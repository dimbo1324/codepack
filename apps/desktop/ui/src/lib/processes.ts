// What may be done to a process, and how the interface names one. The backend verifies
// identity and protection again before acting; these rules decide what is offered.
import type { ManagedProcess, ProcessAction, ProcessSample, Protection } from "@/api/types";

/** A process as it was when the user picked it. Menus and dialogs hold this copy, so a
 * refresh underneath them can never retarget what they are about to do. */
export interface ProcessTarget {
  pid: number;
  startedAtMs: number | null;
  name: string;
  exePath: string | null;
  protection: Protection | null;
}

export type MenuAction = ProcessAction | "kill_tree";
export type ConfirmedAction = Exclude<MenuAction, "restore_priority" | "resume">;

export function targetOf(process: ProcessSample): ProcessTarget {
  return {
    pid: process.pid,
    startedAtMs: process.started_at_ms,
    name: process.name,
    exePath: process.exe_path,
    // Without a start time a PID cannot be told apart from its next owner.
    protection: process.protection ?? (process.started_at_ms === null ? "unidentified" : null),
  };
}

export function processKey(pid: number, startedAtMs: number | null): string {
  return `${pid}:${startedAtMs ?? "?"}`;
}

export function findManaged(
  managed: readonly ManagedProcess[],
  target: Pick<ProcessTarget, "pid" | "startedAtMs">,
): ManagedProcess | undefined {
  return managed.find(
    (entry) => entry.pid === target.pid && entry.started_at_ms === target.startedAtMs,
  );
}

/** Ordered from the safest to the most destructive. */
export function menuActions(managed: ManagedProcess | undefined): MenuAction[] {
  return [
    managed?.lowered ? "restore_priority" : "lower_priority",
    managed?.suspended ? "resume" : "suspend",
    "request_close",
    "kill",
    "kill_tree",
  ];
}

/** Restoring and resuming only put back what homedeck changed; everything else asks. */
export function needsConfirmation(action: MenuAction): action is ConfirmedAction {
  return action !== "restore_priority" && action !== "resume";
}

export function risksUnsavedData(action: ConfirmedAction): boolean {
  return action !== "lower_priority";
}

/** Everything started by `root`, as the current list shows it. A child older than its
 * parent is a reused PID, not a child. */
export function descendantsOf(
  processes: readonly ProcessSample[],
  root: Pick<ProcessTarget, "pid" | "startedAtMs">,
): ProcessSample[] {
  const children = new Map<number, ProcessSample[]>();
  for (const process of processes) {
    if (process.parent_pid === null || process.parent_pid === process.pid) continue;
    const siblings = children.get(process.parent_pid);
    if (siblings) siblings.push(process);
    else children.set(process.parent_pid, [process]);
  }
  const found: ProcessSample[] = [];
  const seen = new Set<number>([root.pid]);
  const queue = [{ pid: root.pid, startedAtMs: root.startedAtMs }];
  for (let index = 0; index < queue.length; index += 1) {
    const parent = queue[index];
    if (!parent) break;
    for (const child of children.get(parent.pid) ?? []) {
      if (seen.has(child.pid)) continue;
      const older =
        child.started_at_ms !== null &&
        parent.startedAtMs !== null &&
        child.started_at_ms < parent.startedAtMs;
      if (older) continue;
      seen.add(child.pid);
      found.push(child);
      queue.push({ pid: child.pid, startedAtMs: child.started_at_ms });
    }
  }
  return found;
}
