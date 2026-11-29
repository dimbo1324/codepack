import type { AutostartEntry, AutostartScope } from "@/api/types";
import type { Translate, TranslationKey } from "@/i18n/translate";

const SOURCE_KEYS: Record<string, TranslationKey> = {
  registry_run: "autostart.source.registry_run",
  registry_run_once: "autostart.source.registry_run_once",
  startup_folder: "autostart.source.startup_folder",
  launch_agent: "autostart.source.launch_agent",
  launch_daemon: "autostart.source.launch_daemon",
  xdg_autostart: "autostart.source.xdg_autostart",
  systemd_user: "autostart.source.systemd_user",
};

/** An unknown source is shown as the backend named it. */
export function sourceLabel(t: Translate, source: string): string {
  const key = SOURCE_KEYS[source];
  return key ? t(key) : source;
}

export type ScopeFilter = AutostartScope | "all";

export function filterAutostart(
  entries: readonly AutostartEntry[],
  scope: ScopeFilter,
  query: string,
): AutostartEntry[] {
  const needle = query.trim().toLowerCase();
  return entries.filter(
    (entry) =>
      (scope === "all" || entry.scope === scope) &&
      (!needle ||
        [entry.name, entry.command, entry.location].some((text) =>
          text.toLowerCase().includes(needle),
        )),
  );
}

/** In the order each source first appears, entries by name inside it. */
export function groupBySource(entries: readonly AutostartEntry[]): [string, AutostartEntry[]][] {
  const groups = new Map<string, AutostartEntry[]>();
  for (const entry of entries) {
    const group = groups.get(entry.source);
    if (group) group.push(entry);
    else groups.set(entry.source, [entry]);
  }
  for (const group of groups.values()) group.sort((a, b) => a.name.localeCompare(b.name));
  return [...groups.entries()];
}

const FILE_PATH = /^(?:[A-Za-z]:[\\/]|\/)/;

/** A registry key is not a place a file manager can show; a file or folder path is. */
export function isRevealable(entry: AutostartEntry): boolean {
  return !entry.source.startsWith("registry") && FILE_PATH.test(entry.location);
}
