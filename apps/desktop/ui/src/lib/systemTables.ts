// Sorting, filtering and summarising for the System module's process and port tables.
import type { PortInfo, PortProtocol, ProcessInfo, SystemSnapshot } from "@/api/types";

export type SortDirection = "asc" | "desc";
export type ProcessSortKey =
  "name" | "pid" | "parent_pid" | "memory_bytes" | "threads" | "exe_path";
export type PortSortKey = "protocol" | "local_port" | "remote" | "state" | "pid" | "process_name";

export interface Sort<K> {
  key: K;
  direction: SortDirection;
}

type Comparable = string | number | null;

/** Missing values sort last in either direction: "unknown" is never the biggest process. */
function compare(a: Comparable, b: Comparable, direction: SortDirection): number {
  if (a === null && b === null) return 0;
  if (a === null) return 1;
  if (b === null) return -1;
  const order =
    typeof a === "number" && typeof b === "number"
      ? a - b
      : String(a).localeCompare(String(b), undefined, { sensitivity: "base", numeric: true });
  return direction === "asc" ? order : -order;
}

function processValue(process: ProcessInfo, key: ProcessSortKey): Comparable {
  return process[key];
}

export function sortProcesses(list: readonly ProcessInfo[], sort: Sort<ProcessSortKey>) {
  return [...list].sort(
    (a, b) =>
      compare(processValue(a, sort.key), processValue(b, sort.key), sort.direction) ||
      a.pid - b.pid,
  );
}

export function filterProcesses(list: readonly ProcessInfo[], query: string): ProcessInfo[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return [...list];
  return list.filter(
    (process) =>
      process.name.toLowerCase().includes(needle) ||
      String(process.pid) === needle ||
      (process.exe_path?.toLowerCase().includes(needle) ?? false),
  );
}

/** A TCP socket in LISTEN, or a UDP socket bound without a peer — UDP has no state, and
 * an unconnected bound socket is what "listening" means for it. */
export function isListening(port: PortInfo): boolean {
  if (port.protocol === "tcp") return port.state === "LISTEN";
  return port.remote_address === null;
}

export interface PortFilter {
  listeningOnly: boolean;
  protocol: PortProtocol | "all";
  query: string;
}

export function formatEndpoint(address: string | null, port: number | null): string {
  if (address === null) return "";
  const host = address.includes(":") ? `[${address}]` : address;
  return port === null ? host : `${host}:${port}`;
}

export function filterPorts(list: readonly PortInfo[], filter: PortFilter): PortInfo[] {
  const needle = filter.query.trim().toLowerCase();
  return list.filter((port) => {
    if (filter.listeningOnly && !isListening(port)) return false;
    if (filter.protocol !== "all" && port.protocol !== filter.protocol) return false;
    if (!needle) return true;
    return (
      String(port.local_port) === needle ||
      String(port.remote_port ?? "") === needle ||
      String(port.pid ?? "") === needle ||
      formatEndpoint(port.local_address, port.local_port).toLowerCase().includes(needle) ||
      formatEndpoint(port.remote_address, port.remote_port).toLowerCase().includes(needle) ||
      (port.process_name?.toLowerCase().includes(needle) ?? false)
    );
  });
}

function portValue(port: PortInfo, key: PortSortKey): Comparable {
  if (key === "remote")
    return port.remote_address === null
      ? null
      : formatEndpoint(port.remote_address, port.remote_port);
  return port[key];
}

export function sortPorts(list: readonly PortInfo[], sort: Sort<PortSortKey>): PortInfo[] {
  return [...list].sort(
    (a, b) =>
      compare(portValue(a, sort.key), portValue(b, sort.key), sort.direction) ||
      a.local_port - b.local_port,
  );
}

/** Fills a missing `process_name` from the process list when the PID is known there. The
 * backend's own name always wins: it was read at the same instant as the socket. */
export function joinPortsToProcesses(
  ports: readonly PortInfo[],
  processes: readonly ProcessInfo[],
): PortInfo[] {
  const names = new Map(processes.map((process) => [process.pid, process.name]));
  return ports.map((port) =>
    port.process_name !== null || port.pid === null || !names.has(port.pid)
      ? port
      : { ...port, process_name: names.get(port.pid) ?? null },
  );
}

export const TOP_PROCESS_COUNT = 5;

export interface SnapshotSummary {
  processes: number;
  listeningTcp: number;
  established: number;
  udp: number;
  topByMemory: ProcessInfo[];
}

export function summarizeSnapshot(
  snapshot: Pick<SystemSnapshot, "processes" | "ports">,
  top = TOP_PROCESS_COUNT,
): SnapshotSummary {
  let listeningTcp = 0;
  let established = 0;
  let udp = 0;
  for (const port of snapshot.ports) {
    if (port.protocol === "udp") udp += 1;
    else if (port.state === "LISTEN") listeningTcp += 1;
    else if (port.state === "ESTABLISHED") established += 1;
  }
  const topByMemory = snapshot.processes
    .filter((process) => process.memory_bytes !== null)
    .sort((a, b) => (b.memory_bytes ?? 0) - (a.memory_bytes ?? 0))
    .slice(0, top);
  return { processes: snapshot.processes.length, listeningTcp, established, udp, topByMemory };
}

export function toggleSort<K>(current: Sort<K>, key: K, numericKeys: readonly K[]): Sort<K> {
  if (current.key === key) {
    return { key, direction: current.direction === "asc" ? "desc" : "asc" };
  }
  return { key, direction: numericKeys.includes(key) ? "desc" : "asc" };
}
