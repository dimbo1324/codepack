import { ArrowRight, FileWarning, Loader2, ShieldCheck, ShieldQuestion } from "lucide-react";
import { useMemo, useState } from "react";

import type { SafetyMode } from "@/api/types";
import { confidenceLabel, severityLabel } from "@/i18n/enums";
import type { TranslationKey } from "@/i18n/translate";
import { useLanguage, useT } from "@/i18n/useT";
import { filterFindings, groupByFile, type SeverityFilter } from "@/lib/findings";
import { formatCount } from "@/lib/format";
import { navigate } from "@/store/navigation";
import { runScan, updateConfig, useSession } from "@/store/pack/session";
import { SearchInput, Segmented } from "@/ui/controls";
import { Badge, EmptyState, Field, Panel, Stat, StatRow } from "@/ui/layout";

import { Lede, RequireProject } from "./Gate";

export function SecuritySlide() {
  return (
    <RequireProject>
      <SecurityBody />
    </RequireProject>
  );
}

function SecurityBody() {
  const t = useT();
  const language = useLanguage();
  const config = useSession((state) => state.config);
  const scan = useSession((state) => state.scan);
  const loading = useSession((state) => state.scanLoading);
  const [severity, setSeverity] = useState<SeverityFilter>("all");
  const [query, setQuery] = useState("");

  const grouped = useMemo(
    () => groupByFile(filterFindings(scan?.findings ?? [], severity, query)),
    [scan, severity, query],
  );

  if (!config) return null;
  const mode = (config.safe_export_mode as SafetyMode) ?? "balanced";

  return (
    <div className="flex flex-col gap-4">
      <Lede
        actions={
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => navigate("pack", "preview")}
          >
            {t("security.continue")}
            <ArrowRight className="size-3.5" aria-hidden />
          </button>
        }
      >
        {t("security.lede")}
      </Lede>
      <Panel>
        <Field label={t("security.safeMode")}>
          <Segmented<SafetyMode>
            label={t("security.safeMode")}
            value={mode}
            showHint
            onChange={(value) => updateConfig({ safe_export_mode: value })}
            options={(["safe", "balanced", "full"] as const).map((value) => ({
              value,
              label: t(`security.safeMode.${value}`),
              hint: t(`security.safeMode.hint.${value}`),
            }))}
          />
        </Field>
      </Panel>
      <Panel
        title={t("security.scan")}
        actions={
          <button type="button" className="btn" disabled={loading} onClick={() => void runScan()}>
            {loading ? (
              <Loader2 className="spin size-3.5" aria-hidden />
            ) : (
              <ShieldCheck className="size-3.5" aria-hidden />
            )}
            {loading ? t("security.scanning") : scan ? t("security.rescan") : t("security.scan")}
          </button>
        }
      >
        {!scan ? (
          <EmptyState
            icon={ShieldQuestion}
            title={t("security.notScanned")}
            text={t("security.notScannedText")}
          />
        ) : (
          <>
            <StatRow>
              <Stat
                label={t("security.stat.scanned")}
                value={formatCount(scan.scanned_files, language)}
              />
              <Stat label={t("security.stat.total")} value={scan.summary.total_findings} />
              <Stat
                label={t("security.stat.critical")}
                value={scan.summary.critical}
                tone={scan.summary.critical > 0 ? "danger" : "neutral"}
              />
              <Stat
                label={t("security.stat.sensitiveFiles")}
                value={scan.summary.sensitive_files}
              />
              <Stat
                label={t("security.stat.potentialSecrets")}
                value={scan.summary.potential_secrets}
              />
              <Stat label={t("security.stat.riskyCode")} value={scan.summary.risky_code} />
            </StatRow>
            {scan.findings.length === 0 ? (
              <EmptyState
                icon={ShieldCheck}
                title={t("security.noFindings")}
                text={t("security.noFindingsText")}
              />
            ) : (
              <>
                <div className="flex flex-wrap items-center gap-2">
                  <Segmented<SeverityFilter>
                    label={t("security.filter.all")}
                    size="sm"
                    value={severity}
                    onChange={setSeverity}
                    options={[
                      { value: "all", label: t("security.filter.all") },
                      { value: "critical", label: t("security.filter.critical") },
                      { value: "warning", label: t("security.filter.warning") },
                    ]}
                  />
                  <SearchInput
                    value={query}
                    onChange={setQuery}
                    placeholder={t("security.search")}
                    clearLabel={t("common.clear")}
                  />
                </div>
                {grouped.length === 0 ? (
                  <p className="text-[length:var(--text-sm)] text-fg-3">
                    {t("security.noMatches")}
                  </p>
                ) : (
                  <ul className="flex flex-col divide-y divide-line rounded-[var(--radius-sm)] border border-line">
                    {grouped.map(([file, findings]) => (
                      <li key={file} className="px-3 py-2">
                        <p className="num selectable flex items-center gap-2 text-[length:var(--text-sm)]">
                          <FileWarning className="size-3.5 text-fg-3" aria-hidden />
                          {file}
                        </p>
                        <ul className="mt-1 flex flex-col gap-1 pl-5">
                          {findings.map((finding, index) => (
                            <li
                              key={`${finding.rule}-${finding.line ?? index}`}
                              className="flex flex-wrap items-center gap-2 text-[length:var(--text-xs)]"
                            >
                              <Badge
                                tone={
                                  finding.severity === "critical"
                                    ? "danger"
                                    : finding.severity === "high"
                                      ? "warning"
                                      : "neutral"
                                }
                              >
                                {severityLabel(t, finding.severity)}
                              </Badge>
                              <span className="text-fg-2">
                                {t(`security.kind.${finding.kind}` as TranslationKey)}
                              </span>
                              <span className="selectable">{finding.message}</span>
                              {finding.line !== null && (
                                <span className="num text-fg-3">:{finding.line}</span>
                              )}
                              <span className="num text-fg-3">{finding.rule}</span>
                              <span className="text-fg-3">
                                {t("security.confidence", {
                                  value: confidenceLabel(t, finding.confidence),
                                })}
                              </span>
                            </li>
                          ))}
                        </ul>
                      </li>
                    ))}
                  </ul>
                )}
              </>
            )}
          </>
        )}
      </Panel>
    </div>
  );
}
