import type { AutostartEntry, AutostartScope, ToggleBlock } from "@/api/types";
import type { Translate, TranslationKey } from "@/i18n/translate";
import type { HelpTopicId } from "@/i18n/help/topics";
import { errorCode, withBackendDetail } from "@/lib/processErrors";

const BLOCKED_KEYS: Record<ToggleBlock, TranslationKey> = {
  machine_wide: "autostart.blocked.machine_wide",
  unsupported: "autostart.blocked.unsupported",
  unreadable: "autostart.blocked.unreadable",
  elevated: "autostart.blocked.elevated",
};

export function blockedLabel(t: Translate, block: ToggleBlock | null): string {
  return block === null ? "" : t(BLOCKED_KEYS[block]);
}

const BLOCKED_TOPICS: Record<ToggleBlock, HelpTopicId> = {
  machine_wide: "autostart.machineWide",
  unsupported: "autostart.unsupported",
  unreadable: "autostart.unsupported",
  elevated: "autostart.elevated",
};

/** The help topic that explains a switch: why it is blocked, or what it does. */
export function blockedTopic(block: ToggleBlock | null): HelpTopicId {
  return block === null ? "autostart.toggle" : BLOCKED_TOPICS[block];
}

const lastComponent = (location: string) => location.split(/[\\/]/).pop() ?? location;

/** The same entry after a change: a system entry overridden in the user's folder is then
 * found at another path, with another fingerprint. */
export function counterpart(
  entries: readonly AutostartEntry[],
  entry: AutostartEntry,
): AutostartEntry | undefined {
  return entries.find(
    (other) =>
      other.source === entry.source &&
      other.name === entry.name &&
      lastComponent(other.location) === lastComponent(entry.location),
  );
}

export function entryKey(entry: AutostartEntry): string {
  return `${entry.source}|${entry.scope}|${entry.fingerprint}`;
}

const ERROR_KEYS: Record<string, TranslationKey> = {
  elevated: "autostart.error.elevated",
  changed: "autostart.error.changed",
  not_toggleable: "autostart.error.not_toggleable",
  not_applied: "autostart.error.not_applied",
  unsupported: "system.error.unsupported",
  os: "system.error.os",
};

export function describeAutostartError(t: Translate, error: unknown): string {
  const code = errorCode(error);
  const key = code === null ? undefined : ERROR_KEYS[code];
  const text = key ? t(key) : t("system.error.unknown");
  return key && code !== "os" ? text : withBackendDetail(text, error);
}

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
