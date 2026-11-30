import type { AutostartEntry, AutostartToggleResult } from "../../types";
import type { Args, MockHandlers } from "../context";
import { AUTOSTART, ENVIRONMENT } from "../fixtures";

const refuse = (code: string, message: string) => ({ code, message });

export function inspectHandlers(): MockHandlers {
  const entries: AutostartEntry[] = AUTOSTART.map((entry) => ({ ...entry }));
  return {
    environment_report: () => ENVIRONMENT,
    list_autostart: () => entries.map((entry) => ({ ...entry })),
    set_autostart_enabled: ({ entryRef, enabled }: Args): AutostartToggleResult => {
      const reference = entryRef as { source: string; scope: string; fingerprint: string };
      const entry = entries.find(
        (candidate) =>
          candidate.fingerprint === reference.fingerprint &&
          candidate.source === reference.source &&
          candidate.scope === reference.scope,
      );
      if (!entry) throw refuse("changed", "The startup entry is gone or changed");
      if (!entry.can_toggle) throw refuse("not_toggleable", "This startup entry cannot be changed");
      const changed = entry.enabled !== enabled;
      entry.enabled = enabled as boolean;
      return { name: entry.name, enabled: entry.enabled, changed };
    },
  };
}
