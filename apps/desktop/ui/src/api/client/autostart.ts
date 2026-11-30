import type { AutostartEntry, AutostartToggleResult } from "../types";
import { call } from "./core";

export const listAutostart = (): Promise<AutostartEntry[]> => call("list_autostart");

export const setAutostartEnabled = (
  entry: AutostartEntry,
  enabled: boolean,
): Promise<AutostartToggleResult> =>
  call("set_autostart_enabled", {
    entryRef: { source: entry.source, scope: entry.scope, fingerprint: entry.fingerprint },
    enabled,
  });
