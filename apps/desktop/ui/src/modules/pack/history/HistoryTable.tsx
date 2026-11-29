import { FolderOpen } from "lucide-react";

import type { HistoryEntry } from "@/api/types";
import { diffModeLabel, safeModeLabel } from "@/i18n/enums";
import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatCount, formatRelativeTime } from "@/lib/format";
import { comparisonBlock } from "@/lib/history";
import { revealPath } from "@/store/reveal";
import { useShell } from "@/store/shell";
import { Badge, type Tone } from "@/ui/layout";

const COLUMNS = "grid-cols-[18px_90px_190px_minmax(110px,1fr)_minmax(150px,1.4fr)_60px_84px_32px]";

/** `successful` means "produced a snapshot baseline", not "was not cancelled". */
function statusOf(entry: HistoryEntry): { key: "ok" | "cancelled" | "failed"; tone: Tone } {
  if (entry.cancelled) return { key: "cancelled", tone: "warning" };
  if (!entry.successful) return { key: "failed", tone: "danger" };
  return { key: "ok", tone: "success" };
}

interface HistoryTableProps {
  runs: HistoryEntry[];
  selected: HistoryEntry[];
  onToggle(entry: HistoryEntry): void;
}

export function HistoryTable({ runs, selected, onToggle }: HistoryTableProps) {
  const t = useT();
  const language = useLanguage();
  const profiles = useShell((state) => state.appInfo?.profiles ?? []);
  const none = t("common.none");
  const profileLabel = (key: string | null) =>
    key ? (profiles.find((profile) => profile.key === key)?.label ?? key) : none;

  return (
    <div className="overflow-x-auto" role="table" aria-label={t("pack.history")}>
      <div role="row" className={`data-head ${COLUMNS}`}>
        <span role="columnheader">
          <span className="sr-only">{t("history.compare.column")}</span>
        </span>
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
      {runs.map((entry) => {
        const status = statusOf(entry);
        const block = comparisonBlock(entry, selected);
        const params = { project: entry.project_name, when: entry.started_at_utc };
        const label = t("history.compare.select", params);
        return (
          <div
            role="row"
            key={entry.id}
            data-testid="history-row"
            className={`data-row ${COLUMNS}`}
          >
            <span className="flex" title={block ? t(block) : label}>
              <input
                type="checkbox"
                className="accent-[var(--accent)]"
                aria-label={block ? `${label}. ${t(block)}` : label}
                checked={selected.some((other) => other.id === entry.id)}
                disabled={block !== null}
                onChange={() => onToggle(entry)}
              />
            </span>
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
              {entry.safe_mode ? safeModeLabel(t, entry.safe_mode) : none} ·{" "}
              {entry.diff_mode ? diffModeLabel(t, entry.diff_mode) : none}
            </span>
            <span className="cell num text-right">
              {entry.files_copied === null ? none : formatCount(entry.files_copied, language)}
            </span>
            <span className="cell num text-right">
              {entry.bytes_total === null ? none : formatBytes(entry.bytes_total)}
            </span>
            <span className="cell">
              {entry.result_path && (
                <button
                  type="button"
                  className="btn btn-ghost btn-sm btn-icon"
                  title={t("result.openFolder")}
                  aria-label={t("result.openFolder")}
                  onClick={() => revealPath(entry.result_path ?? "")}
                >
                  <FolderOpen className="size-3.5" aria-hidden />
                </button>
              )}
            </span>
          </div>
        );
      })}
    </div>
  );
}
