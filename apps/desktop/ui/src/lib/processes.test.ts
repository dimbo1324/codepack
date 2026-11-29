import { describe, expect, it } from "vitest";

import { mockProcesses } from "@/api/mock/fixtures";
import type { ProcessSample } from "@/api/types";
import { translate, type Translate } from "@/i18n/translate";

import {
  HEAVY_CPU_PERCENT,
  HEAVY_DISK_BYTES_PER_SECOND,
  HEAVY_MEMORY_BYTES,
  isHeavyCpu,
  isHeavyDisk,
  isHeavyMemory,
} from "./heavy";
import { describeProcessError, errorCode, processErrorText } from "./processErrors";
import {
  descendantsOf,
  findManaged,
  menuActions,
  needsConfirmation,
  risksUnsavedData,
  targetOf,
} from "./processes";
import { sparklinePath } from "./sparkline";
import {
  canOpenInBrowser,
  countConnections,
  DEV_PORT_MAX,
  DEV_PORT_MIN,
  filterPorts,
  sortProcesses,
  summarizeSnapshot,
  totalCpuPercent,
  usedMemoryBytes,
  withConnections,
} from "./systemTables";

const template = mockProcesses()[3] as ProcessSample;
const process = (pid: number, extra: Partial<ProcessSample> = {}): ProcessSample => ({
  ...template,
  pid,
  parent_pid: null,
  started_at_ms: pid,
  protection: null,
  ...extra,
});

const t: Translate = (key, params) => translate("en", key, params);

describe("process targets", () => {
  it("keeps the backend's protection and treats a missing start time as unidentified", () => {
    expect(targetOf(process(1, { protection: "system" })).protection).toBe("system");
    expect(targetOf(process(1, { started_at_ms: null })).protection).toBe("unidentified");
    expect(targetOf(process(1)).protection).toBeNull();
  });

  it("matches a managed entry by PID and start time together", () => {
    const managed = [{ pid: 5, started_at_ms: 50, suspended: true, lowered: false }];
    expect(findManaged(managed, { pid: 5, startedAtMs: 50 })).toBe(managed[0]);
    expect(findManaged(managed, { pid: 5, startedAtMs: 51 })).toBeUndefined();
  });
});

describe("action menu", () => {
  it("is ordered from safe to destructive", () => {
    expect(menuActions(undefined)).toEqual([
      "lower_priority",
      "suspend",
      "request_close",
      "kill",
      "kill_tree",
    ]);
  });

  it("offers to put back what codepack changed", () => {
    const managed = { pid: 1, started_at_ms: 1, suspended: true, lowered: true };
    expect(menuActions(managed).slice(0, 2)).toEqual(["restore_priority", "resume"]);
  });

  it("asks before everything except undoing", () => {
    expect(menuActions(undefined).every(needsConfirmation)).toBe(true);
    expect(needsConfirmation("resume")).toBe(false);
    expect(needsConfirmation("restore_priority")).toBe(false);
  });

  it("warns about unsaved data for every action that can lose it", () => {
    expect(risksUnsavedData("lower_priority")).toBe(false);
    for (const action of ["suspend", "request_close", "kill", "kill_tree"] as const) {
      expect(risksUnsavedData(action)).toBe(true);
    }
  });
});

describe("descendants", () => {
  const list = [
    process(10),
    process(11, { parent_pid: 10 }),
    process(12, { parent_pid: 11 }),
    // Started before its supposed parent: a reused PID, not a child.
    process(5, { parent_pid: 10 }),
    process(13, { parent_pid: 99 }),
  ];

  it("walks the whole tree and ignores a child older than its parent", () => {
    expect(descendantsOf(list, { pid: 10, startedAtMs: 10 }).map((entry) => entry.pid)).toEqual([
      11, 12,
    ]);
  });

  it("survives a parent cycle", () => {
    const cycle = [process(1, { parent_pid: 2 }), process(2, { parent_pid: 1, started_at_ms: 1 })];
    expect(descendantsOf(cycle, { pid: 1, startedAtMs: 1 }).map((entry) => entry.pid)).toEqual([2]);
  });
});

describe("process errors", () => {
  it("turns each code into a sentence in both languages", () => {
    const codes = [
      "elevated",
      "protected",
      "identity_changed",
      "not_found",
      "access_denied",
      "no_window",
      "already_suspended",
      "not_suspended",
      "unsupported",
      "os",
    ];
    const sentences = codes.map((code) => processErrorText(t, code));
    expect(new Set(sentences).size).toBe(codes.length);
    expect(sentences).not.toContain(t("system.error.unknown"));
    for (const code of codes) {
      const russian = processErrorText((key) => translate("ru", key), code);
      expect(russian).toMatch(/[а-яё]/i);
    }
  });

  it("keeps the backend's message and admits an unknown code", () => {
    expect(describeProcessError(t, { code: "weird", message: "boom" })).toBe(
      "The action failed. (boom)",
    );
    expect(errorCode(new Error("x"))).toBeNull();
    expect(errorCode({ code: 5 })).toBeNull();
  });
});

describe("heavy thresholds", () => {
  it("count the threshold itself and never an unknown value", () => {
    expect(isHeavyCpu(HEAVY_CPU_PERCENT)).toBe(true);
    expect(isHeavyCpu(HEAVY_CPU_PERCENT - 0.1)).toBe(false);
    expect(isHeavyMemory(HEAVY_MEMORY_BYTES)).toBe(true);
    expect(isHeavyMemory(HEAVY_MEMORY_BYTES - 1)).toBe(false);
    expect(isHeavyDisk(HEAVY_DISK_BYTES_PER_SECOND)).toBe(true);
    expect([isHeavyCpu(null), isHeavyMemory(null), isHeavyDisk(null)]).toEqual([
      false,
      false,
      false,
    ]);
  });
});

describe("usage totals", () => {
  it("adds processor shares, ignoring unmeasured ones, and caps at the whole machine", () => {
    expect(totalCpuPercent([process(1, { cpu_percent: null })])).toBeNull();
    expect(
      totalCpuPercent([process(1, { cpu_percent: 12 }), process(2, { cpu_percent: null })]),
    ).toBe(12);
    expect(
      totalCpuPercent([process(1, { cpu_percent: 70 }), process(2, { cpu_percent: 70 })]),
    ).toBe(100);
  });

  it("derives used memory only when both figures are known", () => {
    expect(usedMemoryBytes(100, 30)).toBe(70);
    expect(usedMemoryBytes(null, 30)).toBeNull();
    expect(usedMemoryBytes(100, null)).toBeNull();
  });

  it("ranks by processor and by memory separately, leaving idle processes out", () => {
    const processes = [
      process(1, { cpu_percent: 0, memory_bytes: 900 }),
      process(2, { cpu_percent: 40, memory_bytes: 100 }),
      process(3, { cpu_percent: 5, memory_bytes: null }),
    ];
    const summary = summarizeSnapshot({ processes, ports: [] });
    expect(summary.topByCpu.map((entry) => entry.pid)).toEqual([2, 3]);
    expect(summary.topByMemory.map((entry) => entry.pid)).toEqual([1, 2]);
  });

  it("draws gaps where nothing was measured and ends at the right edge", () => {
    expect(sparklinePath([], 3, 100, 20)).toBe("");
    expect(sparklinePath([0, 100], 3, 100, 20)).toBe("M50,19 L100,1");
    expect(sparklinePath([50, null, 50], 3, 100, 20)).toBe("M0,10 h0.01 M100,10 h0.01");
  });
});

describe("ports and connections", () => {
  const socket = {
    protocol: "tcp" as const,
    ip_version: 4 as const,
    local_address: "127.0.0.1",
    local_port: DEV_PORT_MIN,
    remote_address: null,
    remote_port: null,
    state: "LISTEN",
    pid: 1,
    process_name: null,
  };

  it("counts only sockets with a remote peer, per process", () => {
    const peer = { ...socket, state: "ESTABLISHED", remote_address: "1.1.1.1", remote_port: 443 };
    const counts = countConnections([socket, peer, peer, { ...peer, pid: null }]);
    expect([...counts]).toEqual([[1, 2]]);
    const rows = withConnections([process(1), process(2)], [peer]);
    expect(rows.map((row) => row.connections)).toEqual([1, 0]);
    expect(sortProcesses(rows, { key: "connections", direction: "desc" })[0]?.pid).toBe(1);
  });

  it("limits developer ports to the named range, ends included", () => {
    const ports = [DEV_PORT_MIN - 1, DEV_PORT_MIN, DEV_PORT_MAX, DEV_PORT_MAX + 1].map(
      (local_port) => ({ ...socket, local_port }),
    );
    const shown = filterPorts(ports, {
      listeningOnly: false,
      developerOnly: true,
      protocol: "all",
      query: "",
    });
    expect(shown.map((port) => port.local_port)).toEqual([DEV_PORT_MIN, DEV_PORT_MAX]);
  });

  it("offers the browser only for a TCP listener reachable on 127.0.0.1", () => {
    for (const address of ["127.0.0.1", "0.0.0.0", "::"]) {
      expect(canOpenInBrowser({ ...socket, local_address: address })).toBe(true);
    }
    expect(canOpenInBrowser({ ...socket, local_address: "::1" })).toBe(false);
    expect(canOpenInBrowser({ ...socket, local_address: "192.168.1.5" })).toBe(false);
    expect(canOpenInBrowser({ ...socket, protocol: "udp", state: null })).toBe(false);
    expect(canOpenInBrowser({ ...socket, state: "ESTABLISHED" })).toBe(false);
  });
});
