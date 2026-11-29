import { X } from "lucide-react";
import { useMemo, useState } from "react";

import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatCount } from "@/lib/format";
import {
  filterProcesses,
  type ProcessSortKey,
  type Sort,
  sortProcesses,
  toggleSort,
} from "@/lib/systemTables";
import { focusProcess, useSystem } from "@/store/system";
import { SearchInput } from "@/ui/controls";
import { Panel } from "@/ui/layout";
import { VirtualList } from "@/ui/VirtualList";

import { SortHeader } from "./SortHeader";
import { SystemToolbar } from "./SystemToolbar";
import { useSystemData } from "./useSystemData";

const ROW_HEIGHT = 30;
const COLUMNS = "grid-cols-[minmax(140px,1.2fr)_72px_72px_96px_64px_minmax(160px,2fr)]";
const NUMERIC: ProcessSortKey[] = ["pid", "parent_pid", "memory_bytes", "threads"];

export function ProcessesSlide() {
  const t = useT();
  const language = useLanguage();
  useSystemData("processes");
  const processes = useSystem((state) => state.processes);
  const focusPid = useSystem((state) => state.focusPid);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<Sort<ProcessSortKey>>({
    key: "memory_bytes",
    direction: "desc",
  });

  // A focused PID shows the whole list so the jump target can never be filtered away;
  // typing a search ends the focus.
  const effectiveQuery = focusPid === null ? query : "";
  const rows = useMemo(
    () => sortProcesses(filterProcesses(processes, effectiveQuery), sort),
    [processes, effectiveQuery, sort],
  );
  const focusIndex = focusPid === null ? -1 : rows.findIndex((process) => process.pid === focusPid);
  const onSort = (key: ProcessSortKey) => setSort((current) => toggleSort(current, key, NUMERIC));
  const none = t("common.none");

  return (
    <div className="flex h-full min-h-0 flex-col gap-3">
      <SystemToolbar part="processes" />
      <div className="flex flex-wrap items-center gap-2">
        <SearchInput
          value={effectiveQuery}
          onChange={(value) => {
            setQuery(value);
            focusProcess(null);
          }}
          placeholder={t("system.search.processes")}
          clearLabel={t("common.clear")}
        />
        {focusPid !== null && (
          <button type="button" className="btn btn-sm" onClick={() => focusProcess(null)}>
            {t("system.focused", { pid: focusPid })}
            <X className="size-3" aria-hidden />
          </button>
        )}
        <span className="num text-[length:var(--text-xs)] text-fg-3" data-testid="process-count">
          {t("system.rows", {
            shown: formatCount(rows.length, language),
            total: formatCount(processes.length, language),
          })}
        </span>
      </div>
      <Panel
        className="flex min-h-[320px] flex-1 flex-col"
        bodyClassName="flex min-h-0 flex-1 flex-col gap-0 p-0"
      >
        <div role="row" className={`data-head ${COLUMNS}`}>
          <SortHeader label={t("system.column.name")} column="name" sort={sort} onSort={onSort} />
          <SortHeader
            label={t("system.column.pid")}
            column="pid"
            sort={sort}
            onSort={onSort}
            align="right"
          />
          <SortHeader
            label={t("system.column.parent")}
            column="parent_pid"
            sort={sort}
            onSort={onSort}
            align="right"
          />
          <SortHeader
            label={t("system.column.memory")}
            column="memory_bytes"
            sort={sort}
            onSort={onSort}
            align="right"
          />
          <SortHeader
            label={t("system.column.threads")}
            column="threads"
            sort={sort}
            onSort={onSort}
            align="right"
          />
          <SortHeader
            label={t("system.column.path")}
            column="exe_path"
            sort={sort}
            onSort={onSort}
          />
        </div>
        {rows.length === 0 ? (
          <p className="p-4 text-[length:var(--text-sm)] text-fg-3">{t("system.empty")}</p>
        ) : (
          <VirtualList
            label={t("system.processes")}
            count={rows.length}
            rowHeight={ROW_HEIGHT}
            revealIndex={focusIndex}
            renderRow={(index) => {
              const process = rows[index];
              if (!process) return null;
              return (
                <div
                  key={process.pid}
                  role="row"
                  className={`data-row ${COLUMNS}`}
                  data-focused={process.pid === focusPid}
                >
                  <span className="cell font-medium" title={process.name}>
                    {process.name}
                  </span>
                  <span className="cell num text-right">{process.pid}</span>
                  <span className="cell num text-right text-fg-2">
                    {process.parent_pid ?? none}
                  </span>
                  <span className="cell num text-right">
                    {process.memory_bytes === null ? none : formatBytes(process.memory_bytes)}
                  </span>
                  <span className="cell num text-right text-fg-2">{process.threads ?? none}</span>
                  <span
                    className="cell num selectable text-[length:var(--text-xs)] text-fg-3"
                    title={process.exe_path ?? undefined}
                  >
                    {process.exe_path ?? none}
                  </span>
                </div>
              );
            }}
          />
        )}
      </Panel>
    </div>
  );
}
