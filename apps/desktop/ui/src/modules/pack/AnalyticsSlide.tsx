import { useEffect, useState } from "react";

import { readProjectProfile } from "@/api/client";
import type { ProjectProfileSummary } from "@/api/types";
import { riskLabel } from "@/i18n/enums";
import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatCount } from "@/lib/format";
import { useArchiveRun } from "@/store/pack/archiveRun";
import { reportError } from "@/store/toasts";
import { Badge, Panel, ProgressBar, Stat, StatRow, type Tone } from "@/ui/layout";

import { RequireExport } from "./Gate";

const RISK_WIDTH: Record<string, number> = { low: 25, medium: 55, high: 80, critical: 100 };

/** `unknown` is neutral, never "low": claiming safety the bundle never asserted is the
 * one wrong answer here. */
function riskTone(level: string): Tone {
  if (level === "high" || level === "critical") return "danger";
  if (level === "medium") return "warning";
  if (level === "low") return "success";
  return "neutral";
}

export function AnalyticsSlide() {
  return (
    <RequireExport>
      <AnalyticsBody />
    </RequireExport>
  );
}

function AnalyticsBody() {
  const t = useT();
  const language = useLanguage();
  const resultPath = useArchiveRun((state) => state.result?.result_path ?? null);
  const [loaded, setLoaded] = useState<{ path: string; summary: ProjectProfileSummary } | null>(
    null,
  );
  // Keyed by bundle path, so a profile is never shown against a newer bundle.
  const summary = loaded && loaded.path === resultPath ? loaded.summary : null;

  useEffect(() => {
    let live = true;
    if (!resultPath) return;
    readProjectProfile(resultPath)
      .then((profile) => live && setLoaded({ path: resultPath, summary: profile }))
      .catch((error: unknown) => live && reportError("analytics.loadFailed", error));
    return () => {
      live = false;
    };
  }, [resultPath]);

  return (
    <div className="flex flex-col gap-4">
      {summary && (
        <>
          <StatRow>
            <Stat label={t("analytics.stat.files")} value={formatCount(summary.files, language)} />
            <Stat
              label={t("analytics.stat.folders")}
              value={formatCount(summary.folders, language)}
            />
            <Stat
              label={t("analytics.stat.size")}
              value={formatBytes(summary.total_size_bytes, language)}
            />
          </StatRow>
          <div className="grid gap-4 md:grid-cols-2">
            <Panel
              title={t("analytics.riskLevel")}
              help="analytics.risk"
              actions={
                <Badge tone={riskTone(summary.risk_level)}>
                  {summary.risk_level ? riskLabel(t, summary.risk_level) : t("common.none")}
                </Badge>
              }
            >
              <ProgressBar
                value={RISK_WIDTH[summary.risk_level] ?? 0}
                label={t("analytics.riskLevel")}
              />
              {summary.risk_reasons.length > 0 && (
                <>
                  <p className="eyebrow">{t("analytics.riskReasons")}</p>
                  <ul className="list-disc pl-5 text-[length:var(--text-sm)] text-fg-2">
                    {summary.risk_reasons.map((reason) => (
                      <li key={reason}>{reason}</li>
                    ))}
                  </ul>
                </>
              )}
            </Panel>
            <Panel title={t("analytics.stack")} help="analytics.stack">
              <dl className="grid grid-cols-[max-content_1fr] gap-x-6 text-[length:var(--text-sm)]">
                <dt className="text-fg-3">{t("analytics.projectType")}</dt>
                <dd>{summary.project_type || t("common.none")}</dd>
              </dl>
              <div className="flex flex-wrap gap-1.5">
                {summary.detected_stack.length === 0
                  ? t("common.none")
                  : summary.detected_stack.map((item) => (
                      <Badge key={item} tone="accent">
                        {item}
                      </Badge>
                    ))}
              </div>
            </Panel>
          </div>
        </>
      )}
    </div>
  );
}
