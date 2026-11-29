import type { PortInfo, ProcessSample, Protection } from "../../types";

const PROCESS_NAMES = [
  "System",
  "svchost.exe",
  "explorer.exe",
  "chrome.exe",
  "code.exe",
  "node.exe",
  "postgres.exe",
  "rust-analyzer.exe",
  "cargo.exe",
  "msedgewebview2.exe",
  "dwm.exe",
  "RuntimeBroker.exe",
  "docker.exe",
  "python.exe",
  "slack.exe",
];

const PROCESS_COUNT = 1_800;
const PORT_COUNT = 900;
const LISTEN_SHARE = 4;
const UDP_SHARE = 5;
const BYTES_PER_MB = 1_048_576;
const MAX_SMALL_MEMORY_MB = 24;
const MAX_THREADS = 120;
const EPHEMERAL_BASE = 49_152;
const EPHEMERAL_SPAN = 16_000;
const WELL_KNOWN_PORTS = [80, 443, 135, 445, 3000, 5173, 5432, 6379, 8080, 9229];
const BOOT_EPOCH_MS = 1_790_000_000_000;
/** Where the mock puts homedeck itself, in place of one ordinary process. */
const OWN_INDEX = 2;
const OTHER_USER_EVERY = 97;
const UNIDENTIFIED_INDEX = 191;
/** One process in this many ticks over at a trace of processor use. */
const IDLE_EVERY = 53;

/** The busy processes: list index to processor share, memory and disk rate. */
const HEAVY: Record<number, { cpu: number; memoryMb: number; writeMb: number }> = {
  3: { cpu: 31.4, memoryMb: 2_310, writeMb: 1 },
  5: { cpu: 22.8, memoryMb: 1_180, writeMb: 4 },
  7: { cpu: 9.6, memoryMb: 1_640, writeMb: 0 },
  8: { cpu: 14.1, memoryMb: 420, writeMb: 38 },
  6: { cpu: 3.2, memoryMb: 760, writeMb: 6 },
  4: { cpu: 2.1, memoryMb: 910, writeMb: 0 },
  12: { cpu: 1.4, memoryMb: 640, writeMb: 2 },
};

/** Developer ports the mock keeps listening: list position, port, address, owner index. */
const DEV_LISTENERS: ReadonlyArray<[number, number, string, number]> = [
  [0, 3000, "127.0.0.1", 5],
  [4, 5173, "0.0.0.0", 20],
  [8, 5432, "127.0.0.1", 6],
  [12, 8080, "0.0.0.0", 3],
  [16, 9229, "192.168.1.20", 35],
];

function prng(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state * 1_103_515_245 + 12_345) % 2_147_483_648;
    return state / 2_147_483_648;
  };
}

function protectionOf(index: number, name: string): Protection | null {
  if (index === OWN_INDEX) return "own";
  if (index === UNIDENTIFIED_INDEX) return "unidentified";
  if (name === "System" || name === "svchost.exe" || name === "dwm.exe") return "system";
  if (index > 0 && index % OTHER_USER_EVERY === 0) return "other_user";
  return null;
}

export function mockProcesses(seed = 7): ProcessSample[] {
  const next = prng(seed);
  return Array.from({ length: PROCESS_COUNT }, (_, index) => {
    const listed = PROCESS_NAMES[index % PROCESS_NAMES.length] ?? "process.exe";
    const name = index === OWN_INDEX ? "homedeck-desktop.exe" : listed;
    const pid = index === 0 ? 4 : 100 + index * 4;
    const heavy = HEAVY[index];
    const memory = heavy
      ? heavy.memoryMb * BYTES_PER_MB
      : Math.floor(next() ** 3 * MAX_SMALL_MEMORY_MB * BYTES_PER_MB);
    const idle = index % IDLE_EVERY === 0 ? Math.round(next() * 4) / 10 : 0;
    // Every third process hangs below an earlier one, so there are trees to end.
    const parentIndex = index % 3 === 0 && index > 3 ? index - 3 : Math.floor(next() * index);
    const unidentified = index === UNIDENTIFIED_INDEX;
    return {
      pid,
      parent_pid: index === 0 ? null : parentIndex === 0 ? 4 : 100 + parentIndex * 4,
      name,
      exe_path: index === 0 ? null : `C:\\Program Files\\${name.replace(".exe", "")}\\${name}`,
      memory_bytes: index % 37 === 0 && !heavy ? null : memory,
      threads: index % 41 === 0 ? null : 1 + Math.floor(next() * MAX_THREADS),
      started_at_ms: unidentified ? null : BOOT_EPOCH_MS + index * 1_000,
      cpu_time_ms: Math.floor(next() * 100_000),
      disk_read_bytes: Math.floor(next() * 500 * BYTES_PER_MB),
      disk_written_bytes: Math.floor(next() * 200 * BYTES_PER_MB),
      protection: protectionOf(index, name),
      cpu_percent: heavy?.cpu ?? idle,
      disk_read_per_sec: heavy ? Math.floor(next() * 3 * BYTES_PER_MB) : 0,
      disk_write_per_sec: heavy ? heavy.writeMb * BYTES_PER_MB : 0,
    };
  });
}

export function mockPorts(processes: ProcessSample[], seed = 11): PortInfo[] {
  const next = prng(seed);
  return Array.from({ length: PORT_COUNT }, (_, index): PortInfo => {
    const developer = DEV_LISTENERS.find(([position]) => position === index);
    if (developer) {
      const [, port, address, ownerIndex] = developer;
      const owner = processes[ownerIndex];
      return {
        protocol: "tcp",
        ip_version: 4,
        local_address: address,
        local_port: port,
        remote_address: null,
        remote_port: null,
        state: "LISTEN",
        pid: owner?.pid ?? null,
        process_name: owner?.name ?? null,
      };
    }
    const owner = processes[Math.floor(next() * processes.length)];
    const udp = index % UDP_SHARE === 0;
    const listening = !udp && index % LISTEN_SHARE === 0;
    const wellKnown = WELL_KNOWN_PORTS[index % WELL_KNOWN_PORTS.length] ?? 80;
    const ipv6 = index % 7 === 0;
    return {
      protocol: udp ? "udp" : "tcp",
      ip_version: ipv6 ? 6 : 4,
      local_address: ipv6 ? "::" : listening ? "0.0.0.0" : "127.0.0.1",
      local_port:
        listening || udp ? wellKnown + index : EPHEMERAL_BASE + Math.floor(next() * EPHEMERAL_SPAN),
      remote_address: udp || listening ? null : "142.250.74.110",
      remote_port: udp || listening ? null : 443,
      state: udp ? null : listening ? "LISTEN" : index % 3 === 0 ? "TIME_WAIT" : "ESTABLISHED",
      pid: index % 29 === 0 ? null : (owner?.pid ?? null),
      process_name: index % 29 === 0 || index % 13 === 0 ? null : (owner?.name ?? null),
    };
  });
}
