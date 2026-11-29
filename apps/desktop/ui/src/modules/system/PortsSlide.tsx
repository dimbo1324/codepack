import { useMemo, useState } from "react";

import type { PortProtocol } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { formatCount } from "@/lib/format";
import {
  filterPorts,
  formatEndpoint,
  joinPortsToProcesses,
  type PortSortKey,
  type Sort,
  sortPorts,
  toggleSort,
} from "@/lib/systemTables";
import { navigate } from "@/store/navigation";
import { focusProcess, useSystem } from "@/store/system";
import { SearchInput, Segmented, Switch } from "@/ui/controls";
import { Badge, Panel } from "@/ui/layout";
import { VirtualList } from "@/ui/VirtualList";

import { SortHeader } from "./SortHeader";
import { SystemToolbar } from "./SystemToolbar";
import { useSystemData } from "./useSystemData";

const ROW_HEIGHT = 30;
const COLUMNS =
  "grid-cols-[56px_minmax(150px,1.2fr)_minmax(150px,1.2fr)_110px_72px_minmax(120px,1fr)]";
const NUMERIC: PortSortKey[] = ["local_port", "pid"];

export function PortsSlide() {
  const t = useT();
  const language = useLanguage();
  useSystemData("all");
  const ports = useSystem((state) => state.ports);
  const processes = useSystem((state) => state.processes);
  const [listeningOnly, setListeningOnly] = useState(false);
  const [protocol, setProtocol] = useState<PortProtocol | "all">("all");
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<Sort<PortSortKey>>({ key: "local_port", direction: "asc" });

  const joined = useMemo(() => joinPortsToProcesses(ports, processes), [ports, processes]);
  const rows = useMemo(
    () => sortPorts(filterPorts(joined, { listeningOnly, protocol, query }), sort),
    [joined, listeningOnly, protocol, query, sort],
  );
  const onSort = (key: PortSortKey) => setSort((current) => toggleSort(current, key, NUMERIC));
  const none = t("common.none");

  const jump = (pid: number) => {
    focusProcess(pid);
    navigate("system", "processes");
  };

  return (
    <div className="flex h-full min-h-0 flex-col gap-3">
      <SystemToolbar part="all" />
      <div className="flex flex-wrap items-center gap-3">
        <SearchInput
          value={query}
          onChange={setQuery}
          placeholder={t("system.search.ports")}
          clearLabel={t("common.clear")}
        />
        <Segmented<PortProtocol | "all">
          label={t("system.column.protocol")}
          size="sm"
          value={protocol}
          onChange={setProtocol}
          options={[
            { value: "all", label: t("system.filter.all") },
            { value: "tcp", label: "TCP" },
            { value: "udp", label: "UDP" },
          ]}
        />
        <Switch
          label={t("system.filter.listening")}
          checked={listeningOnly}
          onChange={setListeningOnly}
        />
        <span className="num text-[length:var(--text-xs)] text-fg-3" data-testid="port-count">
          {t("system.rows", {
            shown: formatCount(rows.length, language),
            total: formatCount(ports.length, language),
          })}
        </span>
      </div>
      <Panel
        className="flex min-h-[320px] flex-1 flex-col"
        bodyClassName="flex min-h-0 flex-1 flex-col gap-0 p-0"
      >
        <div role="row" className={`data-head ${COLUMNS}`}>
          <SortHeader
            label={t("system.column.protocol")}
            column="protocol"
            sort={sort}
            onSort={onSort}
          />
          <SortHeader
            label={t("system.column.local")}
            column="local_port"
            sort={sort}
            onSort={onSort}
          />
          <SortHeader
            label={t("system.column.remote")}
            column="remote"
            sort={sort}
            onSort={onSort}
          />
          <SortHeader label={t("system.column.state")} column="state" sort={sort} onSort={onSort} />
          <SortHeader
            label={t("system.column.pid")}
            column="pid"
            sort={sort}
            onSort={onSort}
            align="right"
          />
          <SortHeader
            label={t("system.column.process")}
            column="process_name"
            sort={sort}
            onSort={onSort}
          />
        </div>
        {rows.length === 0 ? (
          <p className="p-4 text-[length:var(--text-sm)] text-fg-3">{t("system.empty")}</p>
        ) : (
          <VirtualList
            label={t("system.ports")}
            count={rows.length}
            rowHeight={ROW_HEIGHT}
            renderRow={(index) => {
              const port = rows[index];
              if (!port) return null;
              const local = formatEndpoint(port.local_address, port.local_port);
              return (
                <div
                  key={`${port.protocol}-${local}-${index}`}
                  role="row"
                  data-testid="port-row"
                  className={`data-row ${COLUMNS}`}
                >
                  <span className="cell">
                    <Badge tone={port.protocol === "tcp" ? "accent" : "neutral"}>
                      {port.protocol.toUpperCase()}
                    </Badge>
                  </span>
                  <span className="cell num">{local}</span>
                  <span className="cell num text-fg-2">
                    {formatEndpoint(port.remote_address, port.remote_port) || none}
                  </span>
                  <span className="cell num text-[length:var(--text-xs)] text-fg-2">
                    {port.state ?? none}
                  </span>
                  <span className="cell num text-right">{port.pid ?? none}</span>
                  <span className="cell">
                    {port.pid !== null ? (
                      <button
                        type="button"
                        className="max-w-full truncate text-accent underline-offset-2 hover:underline"
                        title={t("system.jumpToProcess", { pid: port.pid })}
                        onClick={() => jump(port.pid ?? 0)}
                      >
                        {port.process_name ?? t("system.unknown")}
                      </button>
                    ) : (
                      <span className="text-fg-3">{port.process_name ?? t("system.unknown")}</span>
                    )}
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
