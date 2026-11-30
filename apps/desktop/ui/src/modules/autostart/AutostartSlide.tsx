import { Copy, Loader2, Power, RefreshCw } from "lucide-react";
import { useEffect, useState } from "react";

import type { AutostartEntry } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import {
  filterAutostart,
  groupBySource,
  isRevealable,
  type ScopeFilter,
  sourceLabel,
} from "@/lib/autostart";
import { copyText } from "@/lib/clipboard";
import { formatCount } from "@/lib/format";
import { useSlideActive } from "@/modules/slideContext";
import { loadAutostart, useAutostart } from "@/store/autostart";
import { pushToast } from "@/store/toasts";
import { SearchInput, Segmented } from "@/ui/controls";
import { HelpHint } from "@/ui/HelpHint";
import { Badge, EmptyState, Panel } from "@/ui/layout";
import { RevealButton } from "@/ui/RevealButton";

import { EntryToggle } from "./EntryToggle";

export function AutostartSlide() {
  const t = useT();
  const language = useLanguage();
  const active = useSlideActive();
  const entries = useAutostart((state) => state.entries);
  const loading = useAutostart((state) => state.loading);
  const loaded = useAutostart((state) => state.loaded);
  const [query, setQuery] = useState("");
  const [scope, setScope] = useState<ScopeFilter>("all");

  useEffect(() => {
    if (active && !loaded) void loadAutostart();
  }, [active, loaded]);

  const rows = filterAutostart(entries, scope, query);

  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center gap-3">
        <SearchInput
          value={query}
          onChange={setQuery}
          placeholder={t("autostart.search")}
          clearLabel={t("common.clear")}
        />
        <Segmented<ScopeFilter>
          label={t("autostart.scope")}
          size="sm"
          value={scope}
          onChange={setScope}
          options={[
            { value: "all", label: t("system.filter.all") },
            { value: "user", label: t("autostart.scope.user") },
            { value: "machine", label: t("autostart.scope.machine") },
          ]}
        />
        <HelpHint topic="autostart.nextLogin" about={t("autostart.nextLogin.about")} />
        <span className="num text-[length:var(--text-xs)] text-fg-3" data-testid="autostart-count">
          {t("system.rows", {
            shown: formatCount(rows.length, language),
            total: formatCount(entries.length, language),
          })}
        </span>
        <button
          type="button"
          className="btn btn-sm"
          disabled={loading}
          onClick={() => void loadAutostart()}
        >
          {loading ? (
            <Loader2 className="spin size-3" aria-hidden />
          ) : (
            <RefreshCw className="size-3" aria-hidden />
          )}
          {t("common.refresh")}
        </button>
      </div>
      {rows.length === 0 ? (
        <Panel>
          <EmptyState
            icon={Power}
            title={
              !loaded
                ? t("autostart.loading")
                : entries.length === 0
                  ? t("autostart.none")
                  : t("system.empty")
            }
          />
        </Panel>
      ) : (
        groupBySource(rows).map(([source, group]) => (
          <Panel key={source} title={sourceLabel(t, source)}>
            <ul className="flex flex-col" aria-label={sourceLabel(t, source)}>
              {group.map((entry) => (
                <EntryRow key={`${entry.scope}-${entry.location}-${entry.name}`} entry={entry} />
              ))}
            </ul>
          </Panel>
        ))
      )}
    </div>
  );
}

function EntryRow({ entry }: { entry: AutostartEntry }) {
  const t = useT();
  const enabled =
    entry.enabled === null ? "unknown" : entry.enabled ? "enabled" : ("disabled" as const);

  const copyLocation = async () => {
    const copied = await copyText(entry.location);
    pushToast(copied ? "success" : "danger", copied ? "common.copied" : "common.copyFailed");
  };

  return (
    <li
      data-testid="autostart-row"
      className="flex items-start gap-3 border-b border-line py-1.5 text-[length:var(--text-sm)]"
    >
      <div className="min-w-0 flex-1">
        <p className="flex flex-wrap items-center gap-2">
          <span className="font-medium">{entry.name}</span>
          <Badge>{t(`autostart.scope.${entry.scope}`)}</Badge>
          <Badge tone={enabled === "enabled" ? "success" : "neutral"}>
            {t(`autostart.state.${enabled}`)}
          </Badge>
        </p>
        <p className="num selectable break-all text-[length:var(--text-xs)] text-fg-2">
          {entry.command}
        </p>
        <p className="num selectable break-all text-[length:var(--text-2xs)] text-fg-3">
          {entry.location}
        </p>
      </div>
      <EntryToggle entry={entry} />
      {isRevealable(entry) ? (
        <RevealButton path={entry.location} />
      ) : (
        <button
          type="button"
          className="btn btn-ghost btn-sm btn-icon"
          title={t("autostart.copyLocation", { name: entry.name })}
          aria-label={t("autostart.copyLocation", { name: entry.name })}
          onClick={() => void copyLocation()}
        >
          <Copy className="size-3.5" aria-hidden />
        </button>
      )}
    </li>
  );
}
