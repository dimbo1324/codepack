import { describe, expect, it } from "vitest";

import type { PortInfo, ProcessSample } from "@/api/types";

import {
  filterPorts,
  filterProcesses,
  formatEndpoint,
  isListening,
  joinPortsToProcesses,
  sortPorts,
  sortProcesses,
  summarizeSnapshot,
  toggleSort,
} from "./systemTables";

const process = (
  pid: number,
  name: string,
  memory: number | null,
  extra: Partial<ProcessSample> = {},
): ProcessSample => ({
  pid,
  parent_pid: null,
  name,
  exe_path: `C:\\bin\\${name}`,
  memory_bytes: memory,
  threads: 4,
  started_at_ms: pid * 1000,
  cpu_time_ms: null,
  disk_read_bytes: null,
  disk_written_bytes: null,
  protection: null,
  cpu_percent: null,
  disk_read_per_sec: null,
  disk_write_per_sec: null,
  ...extra,
});

const port = (extra: Partial<PortInfo>): PortInfo => ({
  protocol: "tcp",
  ip_version: 4,
  local_address: "127.0.0.1",
  local_port: 8080,
  remote_address: null,
  remote_port: null,
  state: "LISTEN",
  pid: 10,
  process_name: "node.exe",
  ...extra,
});

const PROCESSES = [
  process(10, "node.exe", 300),
  process(20, "Chrome.exe", 900),
  process(30, "zeta.exe", null),
];

describe("processes", () => {
  it("sorts by memory descending with unknown memory last", () => {
    const sorted = sortProcesses(PROCESSES, { key: "memory_bytes", direction: "desc" });
    expect(sorted.map((entry) => entry.pid)).toEqual([20, 10, 30]);
    const ascending = sortProcesses(PROCESSES, { key: "memory_bytes", direction: "asc" });
    expect(ascending.map((entry) => entry.pid)).toEqual([10, 20, 30]);
  });

  it("sorts names case-insensitively", () => {
    expect(
      sortProcesses(PROCESSES, { key: "name", direction: "asc" }).map((entry) => entry.name),
    ).toEqual(["Chrome.exe", "node.exe", "zeta.exe"]);
  });

  it("filters by name, exact PID or path, and never mutates the input", () => {
    expect(filterProcesses(PROCESSES, "CHROME")).toHaveLength(1);
    expect(filterProcesses(PROCESSES, "20").map((entry) => entry.pid)).toEqual([20]);
    expect(filterProcesses(PROCESSES, "c:\\bin")).toHaveLength(3);
    expect(filterProcesses(PROCESSES, "")).not.toBe(PROCESSES);
  });

  it("first click on a numeric column sorts descending, the second flips it", () => {
    const first = toggleSort({ key: "name" as string, direction: "asc" }, "pid", ["pid"]);
    expect(first).toEqual({ key: "pid", direction: "desc" });
    expect(toggleSort(first, "pid", ["pid"])).toEqual({ key: "pid", direction: "asc" });
  });
});

describe("ports", () => {
  const PORTS = [
    port({ local_port: 443 }),
    port({ local_port: 50_000, state: "ESTABLISHED", remote_address: "1.2.3.4", remote_port: 443 }),
    port({ protocol: "udp", state: null, local_port: 53, process_name: null, pid: 20 }),
    port({
      protocol: "udp",
      state: null,
      local_port: 5353,
      remote_address: "5.6.7.8",
      remote_port: 53,
    }),
  ];

  it("treats TCP LISTEN and peerless UDP as listening", () => {
    expect(PORTS.map(isListening)).toEqual([true, false, true, false]);
  });

  it("filters listening-only, by protocol and by search", () => {
    expect(filterPorts(PORTS, { listeningOnly: true, protocol: "all", query: "" })).toHaveLength(2);
    expect(filterPorts(PORTS, { listeningOnly: false, protocol: "udp", query: "" })).toHaveLength(
      2,
    );
    expect(
      filterPorts(PORTS, { listeningOnly: false, protocol: "all", query: "443" }),
    ).toHaveLength(2);
    expect(
      filterPorts(PORTS, { listeningOnly: false, protocol: "all", query: "1.2.3" }),
    ).toHaveLength(1);
    expect(
      filterPorts(PORTS, { listeningOnly: false, protocol: "all", query: "node" }),
    ).toHaveLength(3);
  });

  it("brackets IPv6 hosts", () => {
    expect(formatEndpoint("::1", 80)).toBe("[::1]:80");
    expect(formatEndpoint("10.0.0.1", null)).toBe("10.0.0.1");
    expect(formatEndpoint(null, 80)).toBe("");
  });

  it("sorts by port number", () => {
    expect(
      sortPorts(PORTS, { key: "local_port", direction: "asc" }).map((entry) => entry.local_port),
    ).toEqual([53, 443, 5353, 50_000]);
  });

  it("fills a missing process name from the process list but never overrides one", () => {
    const joined = joinPortsToProcesses(PORTS, PROCESSES);
    expect(joined[2]?.process_name).toBe("Chrome.exe");
    expect(joined[0]?.process_name).toBe("node.exe");
    expect(
      joinPortsToProcesses([port({ pid: 999, process_name: null })], PROCESSES)[0]?.process_name,
    ).toBeNull();
  });
});

describe("summary", () => {
  it("counts sockets by kind and ranks processes by memory", () => {
    const summary = summarizeSnapshot(
      {
        processes: PROCESSES,
        ports: [
          port({}),
          port({ state: "ESTABLISHED" }),
          port({ state: "TIME_WAIT" }),
          port({ protocol: "udp", state: null }),
        ],
      },
      2,
    );
    expect(summary).toMatchObject({ processes: 3, listeningTcp: 1, established: 1, udp: 1 });
    expect(summary.topByMemory.map((entry) => entry.pid)).toEqual([20, 10]);
  });
});
