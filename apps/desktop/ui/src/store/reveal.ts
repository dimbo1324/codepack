import { openResultLocation } from "@/api/client";
import { reportError } from "@/store/toasts";

/** Shows a file or folder in the system's file manager, saying so when it cannot. */
export function revealPath(path: string): void {
  void openResultLocation(path).catch((error: unknown) => reportError("result.openFailed", error));
}
