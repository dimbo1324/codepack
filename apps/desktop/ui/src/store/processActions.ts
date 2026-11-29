// Acting on a process. Every route to a change goes through `requestAction`, and anything
// beyond undoing homedeck's own change waits for `confirmPending`: the function that
// performs an action is private to this module, so no component can skip the question.
import { create } from "zustand";

import { killProcessTree, openLocalPort, processAction, processIsRunning } from "@/api/client";
import type { ManagedProcess, ProcessAction, ProcessIdentity } from "@/api/types";
import { currentTranslate } from "@/i18n/useT";
import { describeProcessError, errorCode, processErrorText } from "@/lib/processErrors";
import {
  type ConfirmedAction,
  descendantsOf,
  type MenuAction,
  needsConfirmation,
  processKey,
  type ProcessTarget,
  targetOf,
} from "@/lib/processes";
import { refreshAfterAction, setSystemHold, useSystem } from "@/store/system";
import { pushToast, reportError } from "@/store/toasts";

/** How long a process is given to close after being asked, and how often it is checked. */
export const CLOSE_WAIT_MS = 5000;
export const CLOSE_POLL_MS = 500;

export interface Anchor {
  top: number;
  bottom: number;
  left: number;
  right: number;
}

export interface ConfirmRequest {
  id: number;
  kind: "confirm";
  action: ConfirmedAction;
  target: ProcessTarget;
  /** What the list shows as started by the target; the backend decides what it ends. */
  children: ProcessTarget[];
  port: number | null;
}

/** Offered when asking politely did not, or could not, work. */
export interface EscalationRequest {
  id: number;
  kind: "escalate";
  reason: "still_running" | "no_window";
  target: ProcessTarget;
  port: number | null;
}

export type PendingRequest = ConfirmRequest | EscalationRequest;

interface ProcessActionsState {
  menu: { target: ProcessTarget; anchor: Anchor } | null;
  /** Dialogs waiting for an answer; the first one is on screen. */
  queue: PendingRequest[];
  /** Processes asked to close and still being watched, by `processKey`. */
  closing: Record<string, ProcessTarget>;
}

const initial: ProcessActionsState = { menu: null, queue: [], closing: {} };

export const useProcessActions = create<ProcessActionsState>()(() => ({ ...initial }));

useProcessActions.subscribe((state) =>
  setSystemHold(state.menu !== null || state.queue.length > 0),
);

let nextId = 1;
/** Moves on every reset, so a watch started before it stops quietly. */
let generation = 0;

export function resetProcessActions(): void {
  generation += 1;
  useProcessActions.setState({ ...initial });
}

export function openProcessMenu(target: ProcessTarget, anchor: Anchor): void {
  useProcessActions.setState({ menu: { target, anchor } });
}

export function closeProcessMenu(): void {
  useProcessActions.setState({ menu: null });
}

function identityOf(target: ProcessTarget): ProcessIdentity | null {
  if (target.protection !== null || target.startedAtMs === null) return null;
  return { pid: target.pid, startedAtMs: target.startedAtMs };
}

/** A dialog takes over from any open menu in one step, so the lists stay held between
 * them and only one overlay ever answers the keyboard. */
function enqueue(request: PendingRequest): void {
  useProcessActions.setState((state) => ({ menu: null, queue: [...state.queue, request] }));
}

export function requestAction(
  target: ProcessTarget,
  action: MenuAction,
  options: { port?: number } = {},
): void {
  const identity = identityOf(target);
  if (!identity) return;
  const key = processKey(target.pid, target.startedAtMs);
  // Already asked and still being watched: a second request would only race the first.
  if (action === "request_close" && useProcessActions.getState().closing[key]) return;
  if (!needsConfirmation(action)) {
    void perform(identity, target, action, null);
    return;
  }
  const children =
    action === "kill_tree"
      ? descendantsOf(useSystem.getState().processes, target).map(targetOf)
      : [];
  enqueue({
    id: nextId++,
    kind: "confirm",
    action,
    target,
    children,
    port: options.port ?? null,
  });
}

function takePending(): PendingRequest | null {
  const [first, ...rest] = useProcessActions.getState().queue;
  if (!first) return null;
  useProcessActions.setState({ queue: rest });
  return first;
}

export function cancelPending(): void {
  takePending();
}

export function confirmPending(): void {
  const request = takePending();
  if (!request) return;
  const identity = identityOf(request.target);
  if (!identity) return;
  const action = request.kind === "escalate" ? "kill" : request.action;
  void perform(identity, request.target, action, request.port);
}

function reportActionError(target: ProcessTarget, error: unknown): void {
  const t = currentTranslate();
  pushToast("danger", "system.action.failed", {
    params: { name: target.name, pid: target.pid },
    detail: describeProcessError(t, error),
  });
}

const DONE_KEYS = {
  lower_priority: "system.done.lower_priority",
  restore_priority: "system.done.restore_priority",
  suspend: "system.done.suspend",
  resume: "system.done.resume",
  request_close: "system.done.request_close",
  kill: "system.done.kill",
} as const satisfies Record<ProcessAction, string>;

async function killTree(identity: ProcessIdentity, target: ProcessTarget): Promise<void> {
  const result = await killProcessTree(identity);
  const params = { name: target.name, pid: target.pid, count: result.killed.length };
  if (result.failed.length === 0) {
    pushToast("success", "system.done.kill_tree", { params });
    return;
  }
  const t = currentTranslate();
  const detail = result.failed
    .map((failure) => `PID ${failure.pid}: ${processErrorText(t, failure.code)}`)
    .join(" ");
  pushToast("danger", "system.done.kill_tree_partial", {
    params: { ...params, failed: result.failed.length },
    detail,
  });
}

async function perform(
  identity: ProcessIdentity,
  target: ProcessTarget,
  action: MenuAction,
  port: number | null,
): Promise<void> {
  try {
    if (action === "kill_tree") {
      await killTree(identity, target);
    } else {
      await processAction(identity, action);
      pushToast(action === "request_close" ? "info" : "success", DONE_KEYS[action], {
        params: { name: target.name, pid: target.pid },
      });
      if (action === "request_close") void watchClose(identity, target, port);
    }
  } catch (error) {
    const code = errorCode(error);
    if (action === "request_close" && (code === "no_window" || code === "unsupported")) {
      enqueue({ id: nextId++, kind: "escalate", reason: "no_window", target, port });
    } else {
      reportActionError(target, error);
    }
  }
  await refreshAfterAction();
}

const delay = (milliseconds: number) =>
  new Promise<void>((resolve) => setTimeout(resolve, milliseconds));

function setClosing(target: ProcessTarget, closing: boolean): void {
  const key = processKey(target.pid, target.startedAtMs);
  useProcessActions.setState((state) => {
    const next = { ...state.closing };
    if (closing) next[key] = target;
    else delete next[key];
    return { closing: next };
  });
}

async function watchClose(
  identity: ProcessIdentity,
  target: ProcessTarget,
  port: number | null,
): Promise<void> {
  const started = generation;
  setClosing(target, true);
  try {
    for (let waited = 0; waited < CLOSE_WAIT_MS; waited += CLOSE_POLL_MS) {
      await delay(CLOSE_POLL_MS);
      if (started !== generation) return;
      const running = await processIsRunning(identity);
      if (started !== generation) return;
      if (!running) {
        pushToast("success", "system.done.closed", {
          params: { name: target.name, pid: target.pid },
        });
        await refreshAfterAction();
        return;
      }
    }
    enqueue({ id: nextId++, kind: "escalate", reason: "still_running", target, port });
  } catch (error) {
    if (started === generation) reportActionError(target, error);
  } finally {
    if (started === generation) setClosing(target, false);
  }
}

/** Puts back everything homedeck changed about one process. Needs no confirmation: it
 * only returns the process to how it was. */
export async function undoManaged(entry: ManagedProcess, name: string): Promise<void> {
  const identity = { pid: entry.pid, startedAtMs: entry.started_at_ms };
  const actions: ProcessAction[] = [];
  if (entry.suspended) actions.push("resume");
  if (entry.lowered) actions.push("restore_priority");
  for (const action of actions) {
    try {
      await processAction(identity, action);
      pushToast("success", DONE_KEYS[action], { params: { name, pid: entry.pid } });
    } catch (error) {
      reportActionError({ ...identity, name, exePath: null, protection: null }, error);
    }
  }
  await refreshAfterAction();
}

export async function openPortInBrowser(port: number): Promise<void> {
  try {
    await openLocalPort(port);
  } catch (error) {
    reportError("system.port.openFailed", error);
  }
}
