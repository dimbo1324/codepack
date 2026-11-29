// Sorting, filtering and summarising for the System module's process and port tables.
import type { PortInfo, PortProtocol, ProcessSample, SystemSnapshot } from "@/api/types";

export type SortDirection = "asc" | "desc";
export type ProcessSortKey =
  | "name"
  | "pid"
  | "parent_pid"
  | "cpu_percent"
  | "memory_bytes"
  | "disk_read_per_sec"
  | "disk_write_per_sec"
  | "connections"
  | "threads"
  | "exe_path";
export type PortSortKey = "protocol" | "local_port" | "remote" | "state" | "pid" | "process_name";

export interface Sort<K> {
  key: K;
  direction: SortDirection;
}

export interface ProcessRow extends ProcessSample {
  connections: number;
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

/** Sockets with a remote peer, per owning PID. */
export function countConnections(ports: readonly PortInfo[]): Map<number, number> {
  const counts = new Map<number, number>();
  for (const port of ports) {
    if (port.pid === null || port.remote_address === null || port.state === "LISTEN") continue;
    counts.set(port.pid, (counts.get(port.pid) ?? 0) + 1);
  }
  return counts;
}

export function withConnections(
  processes: readonly ProcessSample[],
  ports: readonly PortInfo[],
): ProcessRow[] {
  const counts = countConnections(ports);
  return processes.map((process) => ({ ...process, connections: counts.get(process.pid) ?? 0 }));
}

export function sortProcesses<T extends ProcessSample & { connections?: number }>(
  list: readonly T[],
  sort: Sort<ProcessSortKey>,
): T[] {
  return [...list].sort(
    (a, b) =>
      compare(a[sort.key] ?? null, b[sort.key] ?? null, sort.direction) || a.pid - b.pid,
  );
}

export function filterProcesses<T extends ProcessSample>(list: readonly T[], query: string): T[] {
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

export const DEV_PORT_MIN = 3000;
export const DEV_PORT_MAX = 9999;

export function isDeveloperPort(port: PortInfo): boolean {
  return port.local_port >= DEV_PORT_MIN && port.local_port <= DEV_PORT_MAX;
}

/** The backend opens `http://127.0.0.1:<port>`, so only a TCP listener reachable there is
 * offered: a loopback or wildcard address. An IPv6-loopback-only socket is not. */
export function canOpenInBrowser(port: PortInfo): boolean {
  if (port.protocol !== "tcp" || port.state !== "LISTEN") return false;
  const address = port.local_address;
  return address === "0.0.0.0" || address === "::" || address.startsWith("127.");
}

export interface PortFilter {
  listeningOnly: boolean;
  developerOnly?: boolean;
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
    if (filter.developerOnly && !isDeveloperPort(port)) return false;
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
  processes: readonly Pick<ProcessSample, "pid" | "name">[],
): PortInfo[] {
  const names = new Map(processes.map((process) => [process.pid, process.name]));
  return ports.map((port) =>
    port.process_name !== null || port.pid === null || !names.has(port.pid)
      ? port
      : { ...port, process_name: names.get(port.pid) ?? null },
  );
}

export const TOP_PROCESS_COUNT = 5;

function topBy(
  processes: readonly ProcessSample[],
  value: (process: ProcessSample) => number | null,
  count: number,
): ProcessSample[] {
  return processes
    .filter((process) => (value(process) ?? 0) > 0)
    .sort((a, b) => (value(b) ?? 0) - (value(a) ?? 0) || a.pid - b.pid)
    .slice(0, count);
}

export interface SnapshotSummary {
  processes: number;
  listeningTcp: number;
  established: number;
  udp: number;
  topByCpu: ProcessSample[];
  topByMemory: ProcessSample[];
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
  return {
    processes: snapshot.processes.length,
    listeningTcp,
    established,
    udp,
    topByCpu: topBy(snapshot.processes, (process) => process.cpu_percent, top),
    topByMemory: topBy(snapshot.processes, (process) => process.memory_bytes, top),
  };
}

const PERCENT = 100;

/** The whole machine's processor use as the processes add up to it; `null` until at least
 * one process has been sampled twice. */
export function totalCpuPercent(processes: readonly ProcessSample[]): number | null {
  let total: number | null = null;
  for (const process of processes) {
    if (process.cpu_percent !== null) total = (total ?? 0) + process.cpu_percent;
  }
  return total === null ? null : Math.min(PERCENT, total);
}

export function usedMemoryBytes(total: number | null, available: number | null): number | null {
  if (total === null || available === null) return null;
  return Math.max(0, total - available);
}

export function toggleSort<K>(current: Sort<K>, key: K, numericKeys: readonly K[]): Sort<K> {
  if (current.key === key) {
    return { key, direction: current.direction === "asc" ? "desc" : "asc" };
  }
  return { key, direction: numericKeys.includes(key) ? "desc" : "asc" };
}
