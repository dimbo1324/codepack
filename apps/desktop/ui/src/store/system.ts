// The System module's data: a read-only picture of processes and sockets. Nothing here
// can stop or change a process — the backend offers no such command.
import { create } from "zustand";

import { listPorts, listProcesses, systemSnapshot } from "@/api/client";
import type { PortInfo, ProcessInfo } from "@/api/types";
import { reportError } from "@/store/toasts";

export const AUTO_REFRESH_SECONDS = 5;

export type SystemPart = "all" | "processes" | "ports";

export interface SystemState {
  processes: ProcessInfo[];
  ports: PortInfo[];
  takenAt: number | null;
  loading: boolean;
  loaded: boolean;
  /** A PID the Ports slide asked the Processes slide to show. */
  focusPid: number | null;
}

const initial: SystemState = {
  processes: [],
  ports: [],
  takenAt: null,
  loading: false,
  loaded: false,
  focusPid: null,
};

export const useSystem = create<SystemState>()(() => ({ ...initial }));

export function resetSystem(): void {
  useSystem.setState({ ...initial });
}

let inFlight: Promise<void> | null = null;

/** One refresh at a time: an auto-refresh tick that lands while the previous one is still
 * reading would only queue duplicate work. */
export function refreshSystem(part: SystemPart = "all"): Promise<void> {
  if (inFlight) return inFlight;
  useSystem.setState({ loading: true });
  const work = (async () => {
    try {
      if (part === "all") {
        const snapshot = await systemSnapshot();
        useSystem.setState({
          processes: snapshot.processes,
          ports: snapshot.ports,
          takenAt: snapshot.taken_at_unix,
        });
      } else if (part === "processes") {
        useSystem.setState({ processes: await listProcesses(), takenAt: nowUnix() });
      } else {
        useSystem.setState({ ports: await listPorts(), takenAt: nowUnix() });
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

const MS_PER_SECOND = 1000;

function nowUnix(): number {
  return Math.floor(Date.now() / MS_PER_SECOND);
}

export function focusProcess(pid: number | null): void {
  useSystem.setState({ focusPid: pid });
}
