import { Clock, FolderOpen, RefreshCw } from "lucide-react";
import { useEffect, useState } from "react";

import { fetchHistory, openResultLocation } from "@/api/client";
import type { HistoryEntry, HistoryReport } from "@/api/types";
import { diffModeLabel, safeModeLabel } from "@/i18n/enums";
import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatCount, formatRelativeTime } from "@/lib/format";
import { useSlideActive } from "@/modules/slideContext";
import { useSession } from "@/store/pack/session";
import { useShell } from "@/store/shell";
import { reportError } from "@/store/toasts";
import { Segmented } from "@/ui/controls";
import { Badge, EmptyState, Panel, type Tone } from "@/ui/layout";

import { Lede } from "./Gate";

const PAGE_SIZE = 50;

type Scope = "project" | "all";

/** `successful` means "produced a snapshot baseline", not "was not cancelled". */
function statusOf(entry: HistoryEntry): { key: "ok" | "cancelled" | "failed"; tone: Tone } {
  if (entry.cancelled) return { key: "cancelled", tone: "warning" };
  if (!entry.successful) return { key: "failed", tone: "danger" };
  return { key: "ok", tone: "success" };
}

const COLUMNS = "grid-cols-[90px_190px_minmax(120px,1fr)_minmax(160px,1.4fr)_70px_90px_32px]";

export function HistorySlide() {
  const t = useT();
  const language = useLanguage();
  const active = useSlideActive();
  const projectRoot = useSession((state) => state.project?.root ?? null);
  const profiles = useShell((state) => state.appInfo?.profiles ?? []);
  const [scope, setScope] = useState<Scope>(projectRoot ? "project" : "all");
  const [nonce, setNonce] = useState(0);
  const [loaded, setLoaded] = useState<{ key: string; report: HistoryReport } | null>(null);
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

  const profileLabel = (key: string | null) =>
    key ? (profiles.find((profile) => profile.key === key)?.label ?? key) : t("common.none");

  const reveal = (path: string) =>
    void openResultLocation(path).catch((error: unknown) =>
      reportError("result.openFailed", error),
    );

  return (
    <div className="flex flex-col gap-4">
      <Lede
        actions={
          <>
            <Segmented<Scope>
              label={t("pack.history")}
              size="sm"
              value={scope}
              onChange={setScope}
              options={[
                { value: "project", label: t("history.thisProjectOnly"), disabled: !projectRoot },
                { value: "all", label: t("history.allProjects") },
              ]}
            />
            <button
              type="button"
              className="btn btn-sm"
              disabled={loading}
              onClick={() => setNonce((value) => value + 1)}
            >
              <RefreshCw className="size-3" aria-hidden />
              {t("common.refresh")}
            </button>
          </>
        }
      >
        {t("history.lede")}
      </Lede>
      <Panel bodyClassName="p-0">
        {!report || report.runs.length === 0 ? (
          <EmptyState icon={Clock} title={t("history.empty")} text={t("history.emptyText")} />
        ) : (
          <div className="overflow-x-auto" role="table" aria-label={t("pack.history")}>
            <div role="row" className={`data-head ${COLUMNS}`}>
              <span role="columnheader">{t("history.column.status")}</span>
              <span role="columnheader">{t("history.column.when")}</span>
              <span role="columnheader">{t("history.column.project")}</span>
              <span role="columnheader">{t("history.column.settings")}</span>
              <span role="columnheader" className="text-right">
                {t("history.column.files")}
              </span>
              <span role="columnheader" className="text-right">
                {t("history.column.size")}
              </span>
              <span />
            </div>
            {report.runs.map((entry) => {
              const status = statusOf(entry);
              return (
                <div role="row" key={entry.run_id} className={`data-row ${COLUMNS}`}>
                  <span className="cell">
                    <Badge tone={status.tone}>{t(`history.status.${status.key}`)}</Badge>
                  </span>
                  <span
                    className="cell num text-[length:var(--text-xs)]"
                    title={formatRelativeTime(entry.started_at, language)}
                  >
                    {entry.started_at_utc}
                  </span>
                  <span className="cell" title={entry.project_root}>
                    {entry.project_name}
                  </span>
                  <span className="cell text-fg-2">
                    {profileLabel(entry.profile)} ·{" "}
                    {entry.safe_mode ? safeModeLabel(t, entry.safe_mode) : t("common.none")} ·{" "}
                    {entry.diff_mode ? diffModeLabel(t, entry.diff_mode) : t("common.none")}
                  </span>
                  <span className="cell num text-right">
                    {entry.files_copied === null
                      ? t("common.none")
                      : formatCount(entry.files_copied, language)}
                  </span>
                  <span className="cell num text-right">
                    {entry.bytes_total === null ? t("common.none") : formatBytes(entry.bytes_total)}
                  </span>
                  <span className="cell">
                    {entry.result_path && (
                      <button
                        type="button"
                        className="btn btn-ghost btn-sm btn-icon"
                        title={t("result.openFolder")}
                        aria-label={t("result.openFolder")}
                        onClick={() => reveal(entry.result_path ?? "")}
                      >
                        <FolderOpen className="size-3.5" aria-hidden />
                      </button>
                    )}
                  </span>
                </div>
              );
            })}
          </div>
        )}
      </Panel>
    </div>
  );
}
