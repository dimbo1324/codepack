/** Why codepack refuses to act on a process. `null` means actions are allowed. */
export type Protection = "system" | "own" | "other_user" | "unidentified";

export interface ProcessInfo {
  pid: number;
  parent_pid: number | null;
  name: string;
  exe_path: string | null;
  memory_bytes: number | null;
  threads: number | null;
  started_at_ms: number | null;
  cpu_time_ms: number | null;
  /** Cumulative. On Windows the counters cover all I/O of the process, not only disks. */
  disk_read_bytes: number | null;
  disk_written_bytes: number | null;
  protection: Protection | null;
}

/** A process with the rates the backend derived from two consecutive samples; the first
 * sample of a process carries none. */
export interface ProcessSample extends ProcessInfo {
  /** Share of the whole machine, 0 to 100. */
  cpu_percent: number | null;
  disk_read_per_sec: number | null;
  disk_write_per_sec: number | null;
}

export type PortProtocol = "tcp" | "udp";

export interface PortInfo {
  protocol: PortProtocol;
  ip_version: 4 | 6;
  local_address: string;
  local_port: number;
  remote_address: string | null;
  remote_port: number | null;
  state: string | null;
  pid: number | null;
  process_name: string | null;
}

export interface SystemSnapshot {
  processes: ProcessSample[];
  ports: PortInfo[];
  taken_at_unix: number;
  logical_cpus: number;
  total_memory_bytes: number | null;
  available_memory_bytes: number | null;
}

/** A PID alone can be reused by the OS, so a process is always named with its start time.
 * Spelled as the command arguments are. */
export interface ProcessIdentity {
  pid: number;
  startedAtMs: number;
}

export type ProcessAction =
  "lower_priority" | "restore_priority" | "suspend" | "resume" | "request_close" | "kill";

export interface ProcessActionResult {
  pid: number;
  action: ProcessAction;
  name: string;
}

export interface ProcessFailure {
  pid: number;
  code: string;
  message: string;
}

export interface KillTreeResult {
  killed: number[];
  failed: ProcessFailure[];
}

/** Something codepack itself changed and can undo. */
export interface ManagedProcess {
  pid: number;
  started_at_ms: number;
  suspended: boolean;
  lowered: boolean;
}

/** What a failing process command rejects with. */
export interface ProcessCommandError {
  code: string;
  message: string;
}
