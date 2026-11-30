import { useMemo, useState } from "react";

import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatCompact, formatCount } from "@/lib/format";
import { planRows, selectedTotals } from "@/lib/singleFile";
import {
  buildSingleFilePlan,
  currentPlanStamp,
  selectAllPlannedFiles,
  selectPlannedFile,
  useSingleFilePlan,
} from "@/store/pack/singleFilePlan";
import { useSingleFile } from "@/store/pack/singleFileRun";
import { useSession } from "@/store/pack/session";
import { SearchInput } from "@/ui/controls";
import { Callout, Stat, StatRow } from "@/ui/layout";
import { VirtualList } from "@/ui/VirtualList";

const ROW_HEIGHT = 30;
const COLUMNS = "grid-cols-[18px_minmax(200px,1fr)_96px_90px]";

export function SingleFilePlanView() {
  const t = useT();
  const language = useLanguage();
  const plan = useSingleFilePlan((state) => state.plan);
  const stamp = useSingleFilePlan((state) => state.stamp);
  const known = useSingleFilePlan((state) => state.known);
  const loading = useSingleFilePlan((state) => state.loading);
  const options = useSingleFile();
  // Subscribed so that a settings change elsewhere also marks the plan stale.
  useSession((state) => state.config);
  const [query, setQuery] = useState("");

  const rows = useMemo(
    () => (plan ? planRows(plan.files, known, options.overrides) : []),
    [plan, known, options.overrides],
  );
  const needle = query.trim().toLowerCase();
  const shown = needle ? rows.filter((row) => row.path.toLowerCase().includes(needle)) : rows;

  if (!plan) return null;
  const stale = stamp !== currentPlanStamp(options);
  const selected = selectedTotals(rows);
  const unticked = rows.length - selected.files;
  const none = t("common.none");

  return (
    <section
      className="flex flex-col gap-3 border-t border-line pt-3"
      aria-label={t("onefile.plan.title")}
      data-testid="onefile-plan"
    >
      <h4 className="eyebrow">{t("onefile.plan.title")}</h4>
      {stale && (
        <Callout tone="warning">
          <span className="flex flex-wrap items-center gap-2">
            {t("onefile.plan.stale")}
            <button
              type="button"
              className="btn btn-sm"
              disabled={loading}
              onClick={() => void buildSingleFilePlan()}
            >
              {t("onefile.plan.rebuild")}
            </button>
          </span>
        </Callout>
      )}
      <div className={stale ? "opacity-60" : undefined} data-stale={stale}>
        <StatRow>
          <Stat
            label={t("onefile.plan.files")}
            value={formatCount(plan.files.length, language)}
            tone="success"
          />
          <Stat
            label={t("preview.stat.tokens")}
            value={formatCompact(plan.estimated_tokens, language)}
          />
          <Stat label={t("onefile.result.size")} value={formatBytes(plan.total_bytes, language)} />
          <Stat label={t("onefile.plan.parts")} value={formatCount(plan.parts, language)} />
          <Stat
            label={t("onefile.result.skipped")}
            value={formatCount(
              plan.skipped_binary +
                plan.skipped_too_large +
                plan.skipped_unreadable +
                plan.excluded_by_plan,
              language,
            )}
            hint={t("onefile.result.skippedDetail", {
              binary: plan.skipped_binary,
              large: plan.skipped_too_large,
              unreadable: plan.skipped_unreadable,
              plan: plan.excluded_by_plan,
            })}
          />
        </StatRow>
      </div>
      {plan.warnings.length > 0 && (
        <Callout tone="warning">
          <ul className="max-h-28 overflow-auto" aria-label={t("onefile.plan.warnings")}>
            {plan.warnings.map((warning, index) => (
              <li key={`${index}-${warning}`}>{warning}</li>
            ))}
          </ul>
        </Callout>
      )}
      <div className="flex flex-wrap items-center gap-3">
        <SearchInput
          value={query}
          onChange={setQuery}
          placeholder={t("preview.search")}
          clearLabel={t("common.clear")}
        />
        <span
          className="num text-[length:var(--text-xs)] text-fg-2"
          data-testid="onefile-selection"
        >
          {t("onefile.plan.selected", {
            files: formatCount(selected.files, language),
            tokens: formatCompact(selected.tokens, language),
          })}
        </span>
        {unticked > 0 && (
          <button
            type="button"
            className="btn btn-sm"
            disabled={options.running}
            onClick={selectAllPlannedFiles}
          >
            {t("onefile.plan.selectAll")}
          </button>
        )}
      </div>
      {shown.length === 0 ? (
        <p className="text-[length:var(--text-sm)] text-fg-3">
          {rows.length === 0 ? t("onefile.plan.empty") : t("preview.noMatches")}
        </p>
      ) : (
        <div className="flex h-72 flex-col rounded-[var(--radius-sm)] border border-line">
          <VirtualList
            label={t("onefile.plan.list")}
            count={shown.length}
            rowHeight={ROW_HEIGHT}
            renderRow={(index) => {
              const row = shown[index];
              if (!row) return null;
              return (
                <label
                  key={row.path}
                  role="listitem"
                  data-testid="plan-row"
                  className={`data-row cursor-pointer ${COLUMNS}`}
                >
                  <input
                    type="checkbox"
                    className="accent-[var(--accent)]"
                    checked={row.selected}
                    disabled={options.running}
                    onChange={(event) => selectPlannedFile(row.path, event.target.checked)}
                  />
                  <span
                    className={`cell num text-[length:var(--text-xs)] ${row.selected ? "" : "text-fg-3 line-through"}`}
                    title={row.path}
                  >
                    {row.path}
                  </span>
                  <span className="cell num text-right text-fg-2">
                    {row.sizeBytes === null ? none : formatBytes(row.sizeBytes, language)}
                  </span>
                  <span className="cell num text-right">
                    {row.tokens === null ? none : formatCount(row.tokens, language)}
                  </span>
                </label>
              );
            }}
          />
        </div>
      )}
    </section>
  );
}
