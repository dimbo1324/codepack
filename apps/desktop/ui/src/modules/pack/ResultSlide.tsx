import type { LucideIcon } from "lucide-react";
import {
  BarChart3,
  BookOpen,
  CheckCircle2,
  ClipboardCheck,
  Copy,
  Eye,
  FolderOpen,
  Package,
  TriangleAlert,
} from "lucide-react";

import {
  openDashboard,
  openOnboardingGuide,
  openProjectOverview,
  openResultLocation,
  openReviewChecklist,
} from "@/api/client";
import type { TranslationKey } from "@/i18n/translate";
import { useLanguage, useT } from "@/i18n/useT";
import { copyText } from "@/lib/clipboard";
import { cn } from "@/lib/cn";
import { formatCount } from "@/lib/format";
import { baseName } from "@/lib/paths";
import { navigate } from "@/store/navigation";
import { useArchiveRun } from "@/store/pack/archiveRun";
import { pushToast, reportError } from "@/store/toasts";
import { Callout, Panel, Stat, StatRow } from "@/ui/layout";

import { RequireExport } from "./Gate";
import { AskPanel } from "./result/AskPanel";
import { HandoffPanel } from "./result/HandoffPanel";

interface ReportLink {
  key: TranslationKey;
  hint: TranslationKey;
  icon: LucideIcon;
  open(path: string): Promise<void>;
}

const REPORTS: ReportLink[] = [
  {
    key: "result.openDashboard",
    hint: "result.openDashboard.hint",
    icon: BarChart3,
    open: openDashboard,
  },
  {
    key: "result.openOverview",
    hint: "result.openOverview.hint",
    icon: Eye,
    open: openProjectOverview,
  },
  {
    key: "result.openOnboarding",
    hint: "result.openOnboarding.hint",
    icon: BookOpen,
    open: openOnboardingGuide,
  },
  {
    key: "result.openReviewChecklist",
    hint: "result.openReviewChecklist.hint",
    icon: ClipboardCheck,
    open: openReviewChecklist,
  },
];

function run(action: (path: string) => Promise<void>, path: string): void {
  void action(path).catch((error: unknown) => reportError("result.openFailed", error));
}

export function ResultSlide() {
  return (
    <RequireExport>
      <ResultBody />
    </RequireExport>
  );
}

function ResultBody() {
  const t = useT();
  const language = useLanguage();
  const result = useArchiveRun((state) => state.result);
  if (!result) return null;

  const tone = result.cancelled ? "warning" : result.successful ? "success" : "danger";
  const title = result.cancelled
    ? t("result.titleCancelled")
    : result.successful
      ? t("result.title")
      : t("result.titleIncomplete");
  const path = result.result_path;

  const copyPath = async (value: string) => {
    const copied = await copyText(value);
    pushToast(copied ? "success" : "danger", copied ? "common.copied" : "common.copyFailed");
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="flex items-center gap-3">
          <span
            className={cn(
              "grid size-9 place-items-center rounded-[var(--radius-md)] border",
              tone === "success" && "border-success/40 text-success",
              tone === "warning" && "border-warning/40 text-warning",
              tone === "danger" && "border-danger/40 text-danger",
            )}
          >
            {tone === "success" ? (
              <CheckCircle2 className="size-4.5" aria-hidden />
            ) : (
              <TriangleAlert className="size-4.5" aria-hidden />
            )}
          </span>
          <div>
            <h3 className="text-[length:var(--text-lg)] font-semibold">{title}</h3>
            <p className="lede">{t("result.lede")}</p>
          </div>
        </div>
        <div className="flex gap-2">
          <button type="button" className="btn" onClick={() => navigate("pack", "export")}>
            {t("result.newExport")}
          </button>
          <button type="button" className="btn" onClick={() => navigate("pack", "history")}>
            {t("result.viewHistory")}
          </button>
        </div>
      </div>
      {result.cancelled ? (
        <Callout tone="warning">{t("result.cancelledText")}</Callout>
      ) : (
        !result.successful && <Callout tone="danger">{t("result.incomplete")}</Callout>
      )}
      <StatRow>
        <Stat
          label={t("result.stat.copied")}
          value={formatCount(result.files_copied, language)}
          tone="success"
        />
        <Stat
          label={t("result.stat.skipped")}
          value={formatCount(result.files_skipped, language)}
        />
        <Stat
          label={t("result.stat.errors")}
          value={result.errors}
          tone={result.errors > 0 ? "danger" : "neutral"}
        />
        <Stat
          label={t("result.stat.critical")}
          value={result.critical_findings}
          tone={result.critical_findings > 0 ? "danger" : "neutral"}
        />
      </StatRow>
      {path && (
        <>
          <Panel
            title={
              <span className="flex items-center gap-2">
                <Package className="size-4 text-accent" aria-hidden />
                {baseName(path)}
              </span>
            }
            subtitle={<span className="num selectable">{path}</span>}
            actions={
              <>
                <button type="button" className="btn btn-sm" onClick={() => void copyPath(path)}>
                  <Copy className="size-3" aria-hidden />
                  {t("result.copyPath")}
                </button>
                <button
                  type="button"
                  className="btn btn-sm btn-primary"
                  onClick={() => run(openResultLocation, path)}
                >
                  <FolderOpen className="size-3" aria-hidden />
                  {t("result.openFolder")}
                </button>
              </>
            }
          >
            {result.archives.length > 0 && (
              <div>
                <p className="eyebrow mb-1">{t("result.archives")}</p>
                <ul className="flex flex-col gap-0.5">
                  {result.archives.map((archive) => (
                    <li
                      key={archive}
                      className="num selectable truncate text-[length:var(--text-xs)] text-fg-2"
                    >
                      {archive}
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </Panel>
          <Panel title={t("result.reports")} subtitle={t("result.reports.lede")}>
            <div className="grid gap-2 sm:grid-cols-2">
              {REPORTS.map((report) => (
                <button
                  key={report.key}
                  type="button"
                  onClick={() => run(report.open, path)}
                  className="flex items-start gap-3 rounded-[var(--radius-sm)] border border-line bg-surface-2 p-3 text-left transition-colors hover:border-accent-line hover:bg-accent-soft"
                >
                  <report.icon className="mt-0.5 size-4 shrink-0 text-accent" aria-hidden />
                  <span>
                    <span className="block text-[length:var(--text-sm)] font-medium">
                      {t(report.key)}
                    </span>
                    <span className="block text-[length:var(--text-xs)] text-fg-3">
                      {t(report.hint)}
                    </span>
                  </span>
                </button>
              ))}
            </div>
          </Panel>
          <HandoffPanel resultPath={path} />
          <AskPanel resultPath={path} />
        </>
      )}
    </div>
  );
}
