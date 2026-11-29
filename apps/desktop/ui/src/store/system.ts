// The System module's data: a picture of processes and sockets, plus what homedeck itself
// has changed. Acting on a process lives in `processActions.ts`.
import { create } from "zustand";

import { listPorts, listProcesses, managedProcesses, systemSnapshot } from "@/api/client";
import type { ManagedProcess, PortInfo, ProcessSample, SystemSnapshot } from "@/api/types";
import { percent } from "@/lib/format";
import { totalCpuPercent, usedMemoryBytes } from "@/lib/systemTables";
import { reportError } from "@/store/toasts";

export const AUTO_REFRESH_SECONDS = 5;
/** Rates need two samples; this is how soon the second one follows the very first. */
export const WARMUP_DELAY_MS = 1000;
export const HISTORY_LIMIT = 60;

export type SystemPart = "all" | "processes" | "ports";

export interface UsageSample {
  cpu: number | null;
  memory: number | null;
}

export interface SystemState {
  processes: ProcessSample[];
  ports: PortInfo[];
  takenAt: number | null;
  logicalCpus: number | null;
  totalMemory: number | null;
  availableMemory: number | null;
  /** Oldest first, one entry per full snapshot. */
  history: UsageSample[];
  managed: ManagedProcess[];
  loading: boolean;
  loaded: boolean;
  /** A PID the Ports slide asked the Processes slide to show. */
  focusPid: number | null;
}

const initial: SystemState = {
  processes: [],
  ports: [],
  takenAt: null,
  logicalCpus: null,
  totalMemory: null,
  availableMemory: null,
  history: [],
  managed: [],
  loading: false,
  loaded: false,
  focusPid: null,
};

export const useSystem = create<SystemState>()(() => ({ ...initial }));

let inFlight: Promise<void> | null = null;
let held = false;
let deferred: (() => void) | null = null;

export function resetSystem(): void {
  inFlight = null;
  held = false;
  deferred = null;
  useSystem.setState({ ...initial });
}

/** While a process menu or dialog is open the lists must not move underneath it: a
 * snapshot that arrives meanwhile waits until the hold is released. */
export function setSystemHold(next: boolean): void {
  held = next;
  if (held) return;
  const apply = deferred;
  deferred = null;
  apply?.();
}

export const isSystemHeld = () => held;

function show(apply: () => void): void {
  if (held) deferred = apply;
  else apply();
}

function applySnapshot(snapshot: SystemSnapshot, managed: ManagedProcess[] | null): void {
  const used = usedMemoryBytes(snapshot.total_memory_bytes, snapshot.available_memory_bytes);
  const sample: UsageSample = {
    cpu: totalCpuPercent(snapshot.processes),
    memory:
      used === null || snapshot.total_memory_bytes === null
        ? null
        : percent(used, snapshot.total_memory_bytes),
  };
  useSystem.setState((state) => ({
    processes: snapshot.processes,
    ports: snapshot.ports,
    takenAt: snapshot.taken_at_unix,
    logicalCpus: snapshot.logical_cpus,
    totalMemory: snapshot.total_memory_bytes,
    availableMemory: snapshot.available_memory_bytes,
    history: [...state.history, sample].slice(-HISTORY_LIMIT),
    managed: managed ?? state.managed,
  }));
}

async function readManaged(): Promise<ManagedProcess[] | null> {
  try {
    return await managedProcesses();
  } catch (error) {
    reportError("system.managed.loadFailed", error);
    return null;
  }
}

export async function refreshManaged(): Promise<void> {
  const managed = await readManaged();
  if (managed) useSystem.setState({ managed });
}

/** One refresh at a time: an auto-refresh tick that lands while the previous one is still
 * reading would only queue duplicate work. */
export function refreshSystem(part: SystemPart = "all"): Promise<void> {
  if (inFlight) return inFlight;
  useSystem.setState({ loading: true });
  const work = (async () => {
    try {
      if (part === "all") {
        const [snapshot, managed] = await Promise.all([systemSnapshot(), readManaged()]);
        show(() => applySnapshot(snapshot, managed));
      } else if (part === "processes") {
        const processes = await listProcesses();
        show(() => useSystem.setState({ processes, takenAt: nowUnix() }));
      } else {
        const ports = await listPorts();
        show(() => useSystem.setState({ ports, takenAt: nowUnix() }));
      }
      useSystem.setState({ loaded: true });
    } catch (error) {
      reportError("system.loadFailed", error);
    } finally {
      useSystem.setState({ loading: false });
      inFlight = null;
    }
  })();
  inFlight = work;
  return work;
}

/** A read that began before an action would show the state from before it, so this waits
 * for that one and then reads again. */
export async function refreshAfterAction(): Promise<void> {
  await inFlight;
  await Promise.all([refreshManaged(), refreshSystem("all")]);
}

const MS_PER_SECOND = 1000;

function nowUnix(): number {
  return Math.floor(Date.now() / MS_PER_SECOND);
}

export function focusProcess(pid: number | null): void {
  useSystem.setState({ focusPid: pid });
}
