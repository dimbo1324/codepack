// The Autostart module: what starts with the system, and switching the user's own
// entries. Every switch goes through `switchAutostart`; the confirmation for disabling
// sits in front of it, in the component, and an undo toast reverses it.
import { create } from "zustand";

import { listAutostart, setAutostartEnabled } from "@/api/client";
import type { AutostartEntry } from "@/api/types";
import { currentTranslate } from "@/i18n/useT";
import { counterpart, describeAutostartError, entryKey } from "@/lib/autostart";
import { pushToast, reportError } from "@/store/toasts";

export interface AutostartState {
  entries: AutostartEntry[];
  loading: boolean;
  loaded: boolean;
  /** Entries with a switch in flight, by `entryKey`. */
  switching: Record<string, true>;
}

const initial: AutostartState = { entries: [], loading: false, loaded: false, switching: {} };

export const useAutostart = create<AutostartState>()(() => ({ ...initial }));

export function resetAutostart(): void {
  useAutostart.setState({ ...initial });
}

export async function loadAutostart(): Promise<void> {
  if (useAutostart.getState().loading) return;
  useAutostart.setState({ loading: true });
  try {
    useAutostart.setState({ entries: await listAutostart() });
  } catch (error) {
    reportError("autostart.loadFailed", error);
  } finally {
    useAutostart.setState({ loading: false, loaded: true });
  }
}

async function reload(): Promise<AutostartEntry[]> {
  try {
    const entries = await listAutostart();
    useAutostart.setState({ entries, loaded: true });
    return entries;
  } catch {
    return useAutostart.getState().entries;
  }
}

function setSwitching(key: string, on: boolean): void {
  useAutostart.setState((state) => {
    const switching = { ...state.switching };
    if (on) switching[key] = true;
    else delete switching[key];
    return { switching };
  });
}

/** Sets one entry on or off. A change offers its own undo; undoing offers nothing more. */
export async function switchAutostart(
  entry: AutostartEntry,
  enabled: boolean,
  options: { undoable?: boolean } = {},
): Promise<void> {
  const { undoable = true } = options;
  const key = entryKey(entry);
  if (!entry.can_toggle || useAutostart.getState().switching[key]) return;
  setSwitching(key, true);
  try {
    const result = await setAutostartEnabled(entry, enabled);
    const now = counterpart(await reload(), entry);
    pushToast("success", enabled ? "autostart.done.enabled" : "autostart.done.disabled", {
      params: { name: result.name },
      action:
        undoable && result.changed && now
          ? {
              labelKey: "autostart.undo",
              onClick: () => void switchAutostart(now, !enabled, { undoable: false }),
            }
          : undefined,
    });
  } catch (error) {
    pushToast("danger", "autostart.failed", {
      params: { name: entry.name },
      detail: describeAutostartError(currentTranslate(), error),
    });
    await reload();
  } finally {
    setSwitching(key, false);
  }
}
