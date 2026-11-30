import { X } from "lucide-react";
import { useMemo, useState } from "react";

import { useLanguage, useT } from "@/i18n/useT";
import { formatCount } from "@/lib/format";
import {
  filterProcesses,
  type ProcessSortKey,
  type Sort,
  sortProcesses,
  toggleSort,
  withConnections,
} from "@/lib/systemTables";
import { focusProcess, useSystem } from "@/store/system";
import { SearchInput } from "@/ui/controls";
import { HelpHint } from "@/ui/HelpHint";
import { Panel } from "@/ui/layout";
import { VirtualList } from "@/ui/VirtualList";

import { ManagedStrip } from "./ManagedStrip";
import { PROCESS_COLUMNS, ProcessRowView } from "./ProcessRowView";
import { SortHeader } from "./SortHeader";
import { SystemHeader } from "./SystemHeader";
import { SystemToolbar } from "./SystemToolbar";
import { useSystemData } from "./useSystemData";

const ROW_HEIGHT = 30;

const COLUMNS: ReadonlyArray<{ key: ProcessSortKey; numeric: boolean }> = [
  { key: "name", numeric: false },
  { key: "pid", numeric: true },
  { key: "parent_pid", numeric: true },
  { key: "cpu_percent", numeric: true },
  { key: "memory_bytes", numeric: true },
  { key: "disk_read_per_sec", numeric: true },
  { key: "disk_write_per_sec", numeric: true },
  { key: "connections", numeric: true },
  { key: "threads", numeric: true },
  { key: "exe_path", numeric: false },
];
const NUMERIC = COLUMNS.filter((column) => column.numeric).map((column) => column.key);

export function ProcessesSlide() {
  const t = useT();
  const language = useLanguage();
  useSystemData("all");
  const processes = useSystem((state) => state.processes);
  const ports = useSystem((state) => state.ports);
  const focusPid = useSystem((state) => state.focusPid);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<Sort<ProcessSortKey>>({
    key: "memory_bytes",
    direction: "desc",
  });

  // A focused PID shows the whole list so the jump target can never be filtered away;
  // typing a search ends the focus.
  const effectiveQuery = focusPid === null ? query : "";
  const joined = useMemo(() => withConnections(processes, ports), [processes, ports]);
  const rows = useMemo(
    () => sortProcesses(filterProcesses(joined, effectiveQuery), sort),
    [joined, effectiveQuery, sort],
  );
  const focusIndex = focusPid === null ? -1 : rows.findIndex((process) => process.pid === focusPid);
  const onSort = (key: ProcessSortKey) => setSort((current) => toggleSort(current, key, NUMERIC));

  return (
    <div className="flex h-full min-h-0 flex-col gap-3">
      <SystemToolbar part="all" />
      <ManagedStrip />
      <SystemHeader />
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
        <HelpHint topic="system.network" about={t("system.network")} />
        <span className="num text-[length:var(--text-xs)] text-fg-3" data-testid="process-count">
          {t("system.rows", {
            shown: formatCount(rows.length, language),
            total: formatCount(processes.length, language),
          })}
        </span>
      </div>
      <Panel
        className="flex min-h-[320px] flex-1 flex-col overflow-x-auto"
        bodyClassName="flex min-h-0 min-w-[880px] flex-1 flex-col gap-0 p-0"
      >
        <div role="row" className={`data-head ${PROCESS_COLUMNS}`}>
          <span role="columnheader">
            <span className="sr-only">{t("system.column.actions")}</span>
          </span>
          {COLUMNS.map((column) => (
            <SortHeader
              key={column.key}
              label={t(`system.column.${column.key}`)}
              title={t(`system.column.${column.key}.title`)}
              column={column.key}
              sort={sort}
              onSort={onSort}
              align={column.numeric ? "right" : "left"}
            />
          ))}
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
                <ProcessRowView
                  key={`${process.pid}:${process.started_at_ms}`}
                  process={process}
                  focused={process.pid === focusPid}
                />
              );
            }}
          />
        )}
      </Panel>
    </div>
  );
}
