import { Clock, GitCompareArrows, RefreshCw } from "lucide-react";
import { useEffect, useState } from "react";

import { fetchHistory } from "@/api/client";
import type { HistoryEntry, HistoryReport } from "@/api/types";
import { useT } from "@/i18n/useT";
import { comparisonPair } from "@/lib/history";
import { useSlideActive } from "@/modules/slideContext";
import { useSession } from "@/store/pack/session";
import { reportError } from "@/store/toasts";
import { Segmented } from "@/ui/controls";
import { HelpHint } from "@/ui/HelpHint";
import { EmptyState, Panel } from "@/ui/layout";

import { SlideActions } from "./Gate";
import { ComparisonView } from "./history/ComparisonView";
import { HistoryTable } from "./history/HistoryTable";

const PAGE_SIZE = 50;

type Scope = "project" | "all";
type Pair = NonNullable<ReturnType<typeof comparisonPair>>;

export function HistorySlide() {
  const t = useT();
  const active = useSlideActive();
  const projectRoot = useSession((state) => state.project?.root ?? null);
  const [scope, setScope] = useState<Scope>(projectRoot ? "project" : "all");
  const [nonce, setNonce] = useState(0);
  const [loaded, setLoaded] = useState<{ key: string; report: HistoryReport } | null>(null);
  const [selectedIds, setSelectedIds] = useState<number[]>([]);
  const [compared, setCompared] = useState<Pair | null>(null);
  const root = scope === "project" ? projectRoot : null;
  const key = `${root ?? ""}|${nonce}`;
  const report = loaded?.report ?? null;
  const loading = loaded?.key !== key;

  // Refetched whenever the slide comes back on screen, so a run finished meanwhile shows.
  useEffect(() => {
    if (!active) return;
    let live = true;
    fetchHistory(root, PAGE_SIZE)
      .then((fetched) => live && setLoaded({ key, report: fetched }))
      .catch((error: unknown) => {
        if (!live) return;
        reportError("history.loadFailed", error);
        setLoaded((current) => ({ key, report: current?.report ?? { project: root, runs: [] } }));
      });
    return () => {
      live = false;
    };
  }, [active, key, root]);

  // A run that is no longer listed — another scope, another project — drops out.
  const selected = (report?.runs ?? []).filter((entry) => selectedIds.includes(entry.id));
  const pair = comparisonPair(selected);
  const shownPair =
    compared && pair && pair.base.id === compared.base.id && pair.target.id === compared.target.id
      ? compared
      : null;

  const toggle = (entry: HistoryEntry) => {
    setCompared(null);
    const ids = selected.map((other) => other.id);
    setSelectedIds(
      ids.includes(entry.id) ? ids.filter((id) => id !== entry.id) : [...ids, entry.id],
    );
  };

  return (
    <div className="flex flex-col gap-4">
      <SlideActions>
        <Segmented<Scope>
          label={t("pack.history")}
          size="sm"
          value={scope}
          onChange={(value) => {
            setScope(value);
            setSelectedIds([]);
            setCompared(null);
          }}
          options={[
            { value: "project", label: t("history.thisProjectOnly"), disabled: !projectRoot },
            { value: "all", label: t("history.allProjects") },
          ]}
        />
        <HelpHint topic="history.scope" about={t("pack.history")} />
        <button
          type="button"
          className="btn btn-sm"
          disabled={loading}
          onClick={() => setNonce((value) => value + 1)}
        >
          <RefreshCw className="size-3" aria-hidden />
          {t("common.refresh")}
        </button>
      </SlideActions>
      <div className="flex flex-wrap items-center gap-3">
        <button
          type="button"
          className="btn btn-sm"
          disabled={!pair}
          onClick={() => setCompared(pair)}
        >
          <GitCompareArrows className="size-3" aria-hidden />
          {t("history.compare.button")}
        </button>
        <span className="text-[length:var(--text-xs)] text-fg-3">
          {t("history.compare.hint", { count: selected.length })}
        </span>
        <HelpHint topic="history.compare" about={t("history.compare.button")} />
      </div>
      {shownPair && (
        <ComparisonView
          key={`${shownPair.base.id}-${shownPair.target.id}`}
          base={shownPair.base}
          target={shownPair.target}
          onClose={() => setCompared(null)}
        />
      )}
      <Panel bodyClassName="p-0">
        {!report || report.runs.length === 0 ? (
          <EmptyState icon={Clock} title={t("history.empty")} />
        ) : (
          <HistoryTable runs={report.runs} selected={selected} onToggle={toggle} />
        )}
      </Panel>
    </div>
  );
}
