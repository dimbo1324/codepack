import { runningInTauri, tauriTransport } from "./tauri";
import { setTransport } from "./transport";

/**
 * Picks the host. Inside the desktop shell that is always Tauri. The browser mock exists
 * only in a development build: `import.meta.env.DEV` is a compile-time constant, so a
 * production bundle contains neither the mock nor its fake data.
 */
export async function initTransport(): Promise<void> {
  if (runningInTauri()) {
    setTransport(tauriTransport);
    return;
  }
  if (import.meta.env.DEV) {
    const { createMockTransport } = await import("./mock");
    setTransport(createMockTransport());
    return;
  }
  throw new Error("homedeck must run inside its desktop shell.");
}
