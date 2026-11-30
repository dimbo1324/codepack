import { Loader2, X } from "lucide-react";
import { useEffect, useMemo, useState } from "react";

import { compareExportRuns } from "@/api/client";
import type { ComparisonReport, HistoryEntry } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatCount } from "@/lib/format";
import { type ChangeKind, changeRows } from "@/lib/history";
import { describeCommandError } from "@/lib/commandErrors";
import { Segmented } from "@/ui/controls";
import { Badge, Callout, Panel, Stat, StatRow, type Tone } from "@/ui/layout";
import { VirtualList } from "@/ui/VirtualList";

const ROW_HEIGHT = 30;
const COLUMNS = "grid-cols-[90px_minmax(180px,1fr)_200px]";
const TONES: Record<ChangeKind, Tone> = {
  added: "success",
  removed: "danger",
  modified: "warning",
};

interface ComparisonViewProps {
  base: HistoryEntry;
  target: HistoryEntry;
  onClose(): void;
}

type Answer = { report: ComparisonReport } | { error: unknown };

/** Mounted per pair (keyed by both run ids), so a late reply for another pair has nowhere
 * to land. */
export function ComparisonView({ base, target, onClose }: ComparisonViewProps) {
  const t = useT();
  const [answer, setAnswer] = useState<Answer | null>(null);

  useEffect(() => {
    let live = true;
    compareExportRuns(base.id, target.id)
      .then((report) => live && setAnswer({ report }))
      .catch((error: unknown) => live && setAnswer({ error }));
    return () => {
      live = false;
    };
  }, [base.id, target.id]);

  return (
    <div data-testid="comparison">
      <Panel
        title={t("history.compare.title", { project: target.project_name })}
        subtitle={t("history.compare.range", {
          base: base.started_at_utc,
          target: target.started_at_utc,
        })}
        actions={
          <button type="button" className="btn btn-sm" onClick={onClose}>
            <X className="size-3" aria-hidden />
            {t("history.compare.close")}
          </button>
        }
      >
        {answer === null ? (
          <p className="flex items-center gap-2 text-[length:var(--text-sm)] text-fg-3">
            <Loader2 className="spin size-3.5 text-accent" aria-hidden />
            {t("history.compare.loading")}
          </p>
        ) : "error" in answer ? (
          <Callout tone="danger">
            {t("history.compare.failed")} {describeCommandError(t, answer.error)}
          </Callout>
        ) : (
          <Changes report={answer.report} />
        )}
      </Panel>
    </div>
  );
}

function Changes({ report }: { report: ComparisonReport }) {
  const t = useT();
  const language = useLanguage();
  const [kind, setKind] = useState<ChangeKind | "all">("all");
  const rows = useMemo(() => changeRows(report), [report]);
  const shown = kind === "all" ? rows : rows.filter((row) => row.kind === kind);
  const none = t("common.none");
  const size = (bytes: number | null) => (bytes === null ? none : formatBytes(bytes, language));

  return (
    <>
      <StatRow>
        {(["added", "removed", "modified"] as const).map((entry) => (
          <Stat
            key={entry}
            label={t(`history.compare.${entry}`)}
            value={formatCount(report[entry].length, language)}
            tone={report[entry].length > 0 ? TONES[entry] : "neutral"}
          />
        ))}
        <Stat
          label={t("history.compare.unchanged")}
          value={formatCount(report.unchanged_count, language)}
        />
      </StatRow>
      <Segmented<ChangeKind | "all">
        label={t("history.compare.filter")}
        size="sm"
        value={kind}
        onChange={setKind}
        options={[
          { value: "all", label: t("system.filter.all") },
          { value: "added", label: t("history.compare.added") },
          { value: "removed", label: t("history.compare.removed") },
          { value: "modified", label: t("history.compare.modified") },
        ]}
      />
      {shown.length === 0 ? (
        <p className="text-[length:var(--text-sm)] text-fg-3">{t("history.compare.nothing")}</p>
      ) : (
        <div className="flex h-72 flex-col rounded-[var(--radius-sm)] border border-line">
          <VirtualList
            label={t("history.compare.list")}
            count={shown.length}
            rowHeight={ROW_HEIGHT}
            renderRow={(index) => {
              const row = shown[index];
              if (!row) return null;
              return (
                <div
                  key={`${row.kind}-${row.path}`}
                  role="listitem"
                  data-testid="change-row"
                  className={`data-row ${COLUMNS}`}
                >
                  <span className="cell">
                    <Badge tone={TONES[row.kind]}>{t(`history.compare.${row.kind}`)}</Badge>
                  </span>
                  <span className="cell num text-[length:var(--text-xs)]" title={row.path}>
                    {row.path}
                  </span>
                  <span className="cell num text-right text-fg-2">
                    {row.kind === "modified"
                      ? `${size(row.oldBytes)} → ${size(row.newBytes)}`
                      : size(row.newBytes ?? row.oldBytes)}
                  </span>
                </div>
              );
            }}
          />
        </div>
      )}
    </>
  );
}
