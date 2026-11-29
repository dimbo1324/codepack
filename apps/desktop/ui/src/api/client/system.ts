import type {
  KillTreeResult,
  ManagedProcess,
  PortInfo,
  ProcessAction,
  ProcessActionResult,
  ProcessIdentity,
  ProcessSample,
  SystemSnapshot,
} from "../types";
import { call } from "./core";

export const systemSnapshot = (): Promise<SystemSnapshot> => call("system_snapshot");
export const listProcesses = (): Promise<ProcessSample[]> => call("list_processes");
export const listPorts = (): Promise<PortInfo[]> => call("list_ports");

export const processAction = (
  identity: ProcessIdentity,
  action: ProcessAction,
): Promise<ProcessActionResult> => call("process_action", { ...identity, action });
export const killProcessTree = (identity: ProcessIdentity): Promise<KillTreeResult> =>
  call("kill_process_tree", { ...identity });
export const processIsRunning = (identity: ProcessIdentity): Promise<boolean> =>
  call("process_is_running", { ...identity });
export const managedProcesses = (): Promise<ManagedProcess[]> => call("managed_processes");
export const openLocalPort = (port: number): Promise<void> => call("open_local_port", { port });
