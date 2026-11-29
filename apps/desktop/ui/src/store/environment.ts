// The Environment module: one read-only report of tools, variables and PATH.
import { create } from "zustand";

import { environmentReport } from "@/api/client";
import type { EnvironmentReport } from "@/api/types";
import { reportError } from "@/store/toasts";

export interface EnvironmentState {
  report: EnvironmentReport | null;
  loading: boolean;
  loaded: boolean;
}

const initial: EnvironmentState = { report: null, loading: false, loaded: false };

export const useEnvironment = create<EnvironmentState>()(() => ({ ...initial }));

export function resetEnvironment(): void {
  useEnvironment.setState({ ...initial });
}

export async function loadEnvironmentReport(): Promise<void> {
  if (useEnvironment.getState().loading) return;
  useEnvironment.setState({ loading: true });
  try {
    useEnvironment.setState({ report: await environmentReport() });
  } catch (error) {
    reportError("env.loadFailed", error);
  } finally {
    useEnvironment.setState({ loading: false, loaded: true });
  }
}
