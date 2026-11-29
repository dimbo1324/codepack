import type {
  KillTreeResult,
  ManagedProcess,
  ProcessAction,
  ProcessSample,
  SystemSnapshot,
} from "../../types";
import type { Args, MockContext, MockHandlers } from "../context";
import { mockPorts, mockProcesses } from "../fixtures";

const LOGICAL_CPUS = 16;
const GB = 1024 ** 3;
const TOTAL_MEMORY = 32 * GB;
const CLOSE_TICKS = 6;
/** Background services have no window to ask. */
const WINDOWLESS = new Set(["postgres.exe", "node.exe", "cargo.exe", "rust-analyzer.exe"]);
/** Programs that stay open when asked, as one with an unsaved document would. */
const STUBBORN = new Set(["code.exe"]);

const refuse = (code: string, message: string) => ({ code, message });

export function systemHandlers({ tickMs }: MockContext): MockHandlers {
  let processes = mockProcesses();
  let ports = mockPorts(processes);
  const managed = new Map<number, ManagedProcess>();
  let samples = 0;

  const find = (pid: number, startedAtMs: number) =>
    processes.find((process) => process.pid === pid && process.started_at_ms === startedAtMs);

  const verify = ({ pid, startedAtMs }: Args): ProcessSample => {
    const process = processes.find((candidate) => candidate.pid === pid);
    if (!process) throw refuse("not_found", `No process with PID ${String(pid)}`);
    if (process.protection) throw refuse("protected", `${process.name} is protected`);
    if (process.started_at_ms !== startedAtMs) {
      throw refuse("identity_changed", `PID ${String(pid)} belongs to another process`);
    }
    return process;
  };

  const remove = (pid: number) => {
    processes = processes.filter((process) => process.pid !== pid);
    ports = ports.filter((port) => port.pid !== pid);
    managed.delete(pid);
  };

  const change = (process: ProcessSample, patch: Partial<ManagedProcess>) => {
    const entry = managed.get(process.pid) ?? {
      pid: process.pid,
      started_at_ms: process.started_at_ms ?? 0,
      suspended: false,
      lowered: false,
    };
    const next = { ...entry, ...patch };
    if (next.suspended || next.lowered) managed.set(process.pid, next);
    else managed.delete(process.pid);
  };

  const apply = (process: ProcessSample, action: ProcessAction) => {
    switch (action) {
      case "lower_priority":
        return change(process, { lowered: true });
      case "restore_priority":
        return change(process, { lowered: false });
      case "suspend":
        return change(process, { suspended: true });
      case "resume":
        return change(process, { suspended: false });
      case "request_close":
        if (WINDOWLESS.has(process.name)) {
          throw refuse("no_window", `${process.name} has no window`);
        }
        if (!STUBBORN.has(process.name)) {
          setTimeout(() => remove(process.pid), CLOSE_TICKS * tickMs);
        }
        return;
      case "kill":
        return remove(process.pid);
    }
  };

  /** The first sample has nothing to compare with, so it carries no rates. */
  const sample = (): ProcessSample[] => {
    const first = samples === 0;
    samples += 1;
    const wobble = 1 + ((samples % 5) - 2) / 20;
    return processes.map((process) => {
      const idle = managed.get(process.pid)?.suspended === true;
      if (first) {
        return {
          ...process,
          cpu_percent: null,
          disk_read_per_sec: null,
          disk_write_per_sec: null,
        };
      }
      return {
        ...process,
        cpu_percent: idle ? 0 : Math.round((process.cpu_percent ?? 0) * wobble * 10) / 10,
        disk_read_per_sec: idle ? 0 : process.disk_read_per_sec,
        disk_write_per_sec: idle ? 0 : process.disk_write_per_sec,
      };
    });
  };

  const snapshot = (): SystemSnapshot => ({
    processes: sample(),
    ports,
    taken_at_unix: Math.floor(Date.now() / 1000),
    logical_cpus: LOGICAL_CPUS,
    total_memory_bytes: TOTAL_MEMORY,
    available_memory_bytes: TOTAL_MEMORY - (17 + (samples % 4)) * GB,
  });

  return {
    system_snapshot: snapshot,
    list_processes: sample,
    list_ports: () => ports,
    process_action: (args) => {
      const process = verify(args);
      const action = args.action as ProcessAction;
      apply(process, action);
      return { pid: process.pid, action, name: process.name };
    },
    kill_process_tree: (args): KillTreeResult => {
      const root = verify(args);
      const tree = [root];
      for (let index = 0; index < tree.length; index += 1) {
        const parent = tree[index];
        tree.push(
          ...processes.filter(
            (child) =>
              child.parent_pid === parent?.pid && !child.protection && !tree.includes(child),
          ),
        );
      }
      const killed = tree.reverse().map((process) => process.pid);
      for (const pid of killed) remove(pid);
      return { killed, failed: [] };
    },
    process_is_running: ({ pid, startedAtMs }) =>
      find(pid as number, startedAtMs as number) !== undefined,
    managed_processes: () => [...managed.values()],
    open_local_port: () => undefined,
  };
}
