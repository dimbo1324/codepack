import type { MockHandlers } from "../context";
import { AUTOSTART, ENVIRONMENT } from "../fixtures";

export function inspectHandlers(): MockHandlers {
  return {
    environment_report: () => ENVIRONMENT,
    list_autostart: () => AUTOSTART,
  };
}
