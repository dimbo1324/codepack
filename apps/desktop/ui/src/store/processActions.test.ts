import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { MockOptions } from "@/api/mock";
import { targetOf } from "@/lib/processes";
import { callsOf, installMock, resetStores } from "@/test/harness";

import {
  cancelPending,
  CLOSE_POLL_MS,
  CLOSE_WAIT_MS,
  closeProcessMenu,
  confirmPending,
  openProcessMenu,
  requestAction,
  resetProcessActions,
  undoManaged,
  useProcessActions,
} from "./processActions";
import { isSystemHeld, refreshSystem, useSystem } from "./system";
import { useToasts } from "./toasts";

const CHROME = 112;
const STUBBORN_EDITOR = 116;
const WINDOWLESS_SERVER = 120;
const SYSTEM_PID = 4;
const CHANGING = ["process_action", "kill_process_tree"];

async function setUp(options: MockOptions = {}) {
  const mock = installMock(options);
  await refreshSystem();
  return mock;
}

function target(pid: number) {
  const process = useSystem.getState().processes.find((entry) => entry.pid === pid);
  if (!process) throw new Error(`no mock process ${pid}`);
  return targetOf(process);
}

const queue = () => useProcessActions.getState().queue;
const toastKeys = () => useToasts.getState().items.map((toast) => toast.titleKey);
const settle = () => vi.advanceTimersByTimeAsync(0);

beforeEach(() => {
  resetStores();
  vi.useFakeTimers();
});
afterEach(() => {
  resetProcessActions();
  vi.useRealTimers();
});

describe("confirmation", () => {
  it.each(["lower_priority", "suspend", "request_close", "kill", "kill_tree"] as const)(
    "sends nothing for %s until the user confirms",
    async (action) => {
      const mock = await setUp();
      requestAction(target(CHROME), action);
      await vi.advanceTimersByTimeAsync(CLOSE_WAIT_MS * 2);
      expect(callsOf(mock, ...CHANGING)).toEqual([]);
      expect(queue()).toMatchObject([{ kind: "confirm", action }]);

      confirmPending();
      await settle();
      expect(callsOf(mock, ...CHANGING)).toHaveLength(1);
    },
  );

  it("sends nothing at all when the dialog is cancelled", async () => {
    const mock = await setUp();
    requestAction(target(CHROME), "kill");
    cancelPending();
    confirmPending();
    await settle();
    expect(callsOf(mock, ...CHANGING)).toEqual([]);
    expect(queue()).toEqual([]);
  });

  it("acts once however often confirm is pressed", async () => {
    const mock = await setUp();
    requestAction(target(CHROME), "kill");
    confirmPending();
    confirmPending();
    await settle();
    expect(callsOf(mock, "process_action")).toHaveLength(1);
  });

  it("names the process by PID and start time, whatever the list does meanwhile", async () => {
    const mock = await setUp();
    const chosen = target(CHROME);
    requestAction(chosen, "kill");
    useSystem.setState((state) => ({ processes: [...state.processes].reverse().slice(5) }));
    confirmPending();
    await settle();
    expect(callsOf(mock, "process_action")[0]?.args).toEqual({
      pid: CHROME,
      startedAtMs: chosen.startedAtMs,
      action: "kill",
    });
  });
});

describe("protection", () => {
  it.each(["lower_priority", "suspend", "request_close", "kill", "kill_tree", "resume"] as const)(
    "refuses %s on a protected process before any call or dialog",
    async (action) => {
      const mock = await setUp();
      requestAction(target(SYSTEM_PID), action);
      await settle();
      expect(queue()).toEqual([]);
      expect(callsOf(mock, ...CHANGING)).toEqual([]);
    },
  );

  it("refuses a process without a start time", async () => {
    const mock = await setUp();
    requestAction({ ...target(CHROME), startedAtMs: null }, "kill");
    await settle();
    expect(queue()).toEqual([]);
    expect(callsOf(mock, ...CHANGING)).toEqual([]);
  });
});

describe("asking to close", () => {
  it("reports a process that closes, without offering force", async () => {
    const mock = await setUp();
    requestAction(target(CHROME), "request_close");
    confirmPending();
    await vi.advanceTimersByTimeAsync(CLOSE_POLL_MS * 2);
    expect(callsOf(mock, "process_is_running")).toHaveLength(1);
    expect(toastKeys()).toContain("system.done.closed");
    expect(useProcessActions.getState().closing).toEqual({});
    await vi.advanceTimersByTimeAsync(CLOSE_WAIT_MS * 2);
    expect(queue()).toEqual([]);
  });

  it("watches for the whole wait, then offers force kill and waits for a yes", async () => {
    const mock = await setUp();
    requestAction(target(STUBBORN_EDITOR), "request_close");
    confirmPending();
    await vi.advanceTimersByTimeAsync(CLOSE_WAIT_MS - CLOSE_POLL_MS);
    expect(queue()).toEqual([]);
    expect(Object.keys(useProcessActions.getState().closing)).toHaveLength(1);

    await vi.advanceTimersByTimeAsync(CLOSE_POLL_MS * 2);
    expect(callsOf(mock, "process_is_running")).toHaveLength(CLOSE_WAIT_MS / CLOSE_POLL_MS);
    expect(queue()).toMatchObject([{ kind: "escalate", reason: "still_running" }]);
    expect(callsOf(mock, "process_action")).toHaveLength(1);

    confirmPending();
    await settle();
    expect(callsOf(mock, "process_action").at(-1)?.args).toMatchObject({
      pid: STUBBORN_EDITOR,
      action: "kill",
    });
  });

  it("leaves the process alone when force kill is declined", async () => {
    const mock = await setUp();
    requestAction(target(STUBBORN_EDITOR), "request_close");
    confirmPending();
    await vi.advanceTimersByTimeAsync(CLOSE_WAIT_MS + CLOSE_POLL_MS);
    cancelPending();
    await vi.advanceTimersByTimeAsync(CLOSE_WAIT_MS);
    expect(callsOf(mock, "process_action")).toHaveLength(1);
  });

  it("offers force kill at once when there is no window to ask", async () => {
    const mock = await setUp();
    requestAction(target(WINDOWLESS_SERVER), "request_close");
    confirmPending();
    await settle();
    expect(queue()).toMatchObject([{ kind: "escalate", reason: "no_window" }]);
    expect(callsOf(mock, "process_is_running")).toEqual([]);
    expect(toastKeys()).not.toContain("system.action.failed");
  });

  it("does not ask the same process again while it is still being watched", async () => {
    const mock = await setUp();
    requestAction(target(STUBBORN_EDITOR), "request_close");
    confirmPending();
    await settle();
    requestAction(target(STUBBORN_EDITOR), "request_close");
    expect(queue()).toEqual([]);
    requestAction(target(STUBBORN_EDITOR), "kill");
    expect(queue()).toMatchObject([{ action: "kill" }]);
    expect(callsOf(mock, "process_action")).toHaveLength(1);
  });

  it("closes an open menu when the offer to force kill arrives", async () => {
    await setUp();
    requestAction(target(STUBBORN_EDITOR), "request_close");
    confirmPending();
    await settle();
    openProcessMenu(target(CHROME), { top: 0, bottom: 0, left: 0, right: 0 });
    await vi.advanceTimersByTimeAsync(CLOSE_WAIT_MS + CLOSE_POLL_MS);
    expect(useProcessActions.getState().menu).toBeNull();
    expect(queue()).toMatchObject([{ kind: "escalate", target: { pid: STUBBORN_EDITOR } }]);
    expect(isSystemHeld()).toBe(true);
  });

  it("stops watching and says why when the check itself fails", async () => {
    await setUp({
      overrides: {
        process_is_running: () => {
          throw { code: "access_denied", message: "no" };
        },
      },
    });
    requestAction(target(STUBBORN_EDITOR), "request_close");
    confirmPending();
    await vi.advanceTimersByTimeAsync(CLOSE_WAIT_MS * 2);
    expect(queue()).toEqual([]);
    expect(useProcessActions.getState().closing).toEqual({});
    expect(toastKeys()).toContain("system.action.failed");
  });
});

describe("outcomes", () => {
  it("shows a refusal in human words chosen by its code", async () => {
    await setUp({
      overrides: {
        process_action: () => {
          throw { code: "identity_changed", message: "pid reused" };
        },
      },
    });
    requestAction(target(CHROME), "kill");
    confirmPending();
    await settle();
    expect(useToasts.getState().items.at(-1)).toMatchObject({
      tone: "danger",
      titleKey: "system.action.failed",
      detail: "The PID now belongs to a different process. Nothing was changed. (pid reused)",
    });
  });

  it("lists what a tree kill could not end", async () => {
    await setUp({
      overrides: {
        kill_process_tree: () => ({
          killed: [1, 2],
          failed: [{ pid: 3, code: "access_denied", message: "x" }],
        }),
      },
    });
    requestAction(target(CHROME), "kill_tree");
    confirmPending();
    await settle();
    expect(useToasts.getState().items.at(-1)).toMatchObject({
      tone: "danger",
      titleKey: "system.done.kill_tree_partial",
      detail: "PID 3: The operating system refused: access denied.",
    });
  });

  it("records what was changed and undoes it with no further question", async () => {
    const mock = await setUp();
    requestAction(target(CHROME), "suspend");
    confirmPending();
    await settle();
    requestAction(target(CHROME), "lower_priority");
    confirmPending();
    await settle();
    const [entry] = useSystem.getState().managed;
    expect(entry).toMatchObject({ pid: CHROME, suspended: true, lowered: true });

    if (!entry) return;
    await undoManaged(entry, "chrome.exe");
    expect(queue()).toEqual([]);
    expect(callsOf(mock, "process_action").map((call) => call.args.action)).toEqual([
      "suspend",
      "lower_priority",
      "resume",
      "restore_priority",
    ]);
    expect(useSystem.getState().managed).toEqual([]);
  });
});

describe("holding the lists still", () => {
  it("applies a refresh only after the menu and dialogs are closed", async () => {
    await setUp();
    const before = useSystem.getState().processes;
    openProcessMenu(target(CHROME), { top: 0, bottom: 0, left: 0, right: 0 });
    await refreshSystem();
    expect(useSystem.getState().processes).toBe(before);

    // The order the menu uses: the dialog is queued before the menu closes.
    requestAction(target(CHROME), "kill");
    closeProcessMenu();
    expect(useSystem.getState().processes).toBe(before);
    await refreshSystem();
    expect(useSystem.getState().processes).toBe(before);
    expect(isSystemHeld()).toBe(true);

    cancelPending();
    expect(isSystemHeld()).toBe(false);
    expect(useSystem.getState().processes).not.toBe(before);
  });
});
