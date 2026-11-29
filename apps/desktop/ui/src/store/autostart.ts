// The Autostart module: a read-only list of what starts with the system.
import { create } from "zustand";

import { listAutostart } from "@/api/client";
import type { AutostartEntry } from "@/api/types";
import { reportError } from "@/store/toasts";

export interface AutostartState {
  entries: AutostartEntry[];
  loading: boolean;
  loaded: boolean;
}

const initial: AutostartState = { entries: [], loading: false, loaded: false };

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
