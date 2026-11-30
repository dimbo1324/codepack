import { ClipboardList, FolderOpen } from "lucide-react";

import type { InventoryReport } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatCount, formatDuration } from "@/lib/format";
import {
  COUNTED_STATUSES,
  countOf,
  folderLabel,
  needsAttention,
  sectionTitle,
  wroteSecrets,
} from "@/lib/inventory";
import { useInventory } from "@/store/inventory";
import { revealPath } from "@/store/reveal";
import { HelpHint } from "@/ui/HelpHint";
import { Badge, EmptyState, Panel, Stat, StatRow, type Tone } from "@/ui/layout";

const STATUS_TONE: Record<(typeof COUNTED_STATUSES)[number], Tone> = {
  ok: "success",
  partial: "warning",
  failed: "danger",
  skipped: "neutral",
  unavailable: "neutral",
};

export function ResultSlide() {
  const t = useT();
  const report = useInventory((state) => state.report);

  if (!report) {
    return (
      <Panel>
        <EmptyState icon={ClipboardList} title={t("inventory.result.none")} />
      </Panel>
    );
  }
  return <ResultBody report={report} />;
}

function ResultBody({ report }: { report: InventoryReport }) {
  const t = useT();
  const language = useLanguage();
  const folder = folderLabel(report.folder);
  const attention = report.sections.filter(needsAttention);

  return (
    <div className="flex flex-col gap-4" data-testid="inventory-result">
      <div className="flex flex-wrap items-center gap-2">
        {wroteSecrets(report) && (
          <span className="flex items-center gap-1.5">
            <Badge tone="warning">{t("inventory.result.secrets")}</Badge>
            <HelpHint topic="inventory.secrets" about={t("inventory.result.secrets")} />
          </span>
        )}
        {report.cancelled && <Badge tone="warning">{t("inventory.result.cancelled")}</Badge>}
      </div>
      <StatRow>
        {COUNTED_STATUSES.map((status) => (
          <Stat
            key={status}
            label={t(`inventory.status.${status}`)}
            value={formatCount(countOf(report, status), language)}
            tone={countOf(report, status) > 0 ? STATUS_TONE[status] : "neutral"}
            help={status === "ok" ? "inventory.statuses" : undefined}
          />
        ))}
        <Stat label={t("inventory.result.duration")} value={formatDuration(report.duration_ms)} />
        <Stat
          label={t("inventory.result.size")}
          value={formatBytes(report.total_bytes, language)}
        />
      </StatRow>
      <Panel title={t("inventory.result.folder")}>
        <div className="flex flex-wrap items-center gap-3">
          <span
            className="num selectable min-w-0 flex-1 break-all text-[length:var(--text-xs)]"
            data-testid="inventory-folder"
          >
            {folder}
          </span>
          <button type="button" className="btn btn-primary" onClick={() => revealPath(folder)}>
            <FolderOpen className="size-3.5" aria-hidden />
            {t("inventory.result.open")}
          </button>
        </div>
      </Panel>
      {attention.length > 0 && (
        <Panel title={t("inventory.result.attention")}>
          <ul className="flex flex-col" aria-label={t("inventory.result.attention")}>
            {attention.map((section) => (
              <li
                key={section.id}
                className="flex items-center gap-3 border-b border-line py-1.5 text-[length:var(--text-sm)]"
              >
                <span className="min-w-0 flex-1 truncate">
                  {sectionTitle(t, section.id, section.title)}
                </span>
                <Badge tone={section.status === "failed" ? "danger" : "neutral"}>
                  {t(`inventory.status.${section.status}`)}
                </Badge>
              </li>
            ))}
          </ul>
        </Panel>
      )}
    </div>
  );
}
