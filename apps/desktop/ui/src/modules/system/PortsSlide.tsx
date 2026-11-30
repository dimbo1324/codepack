import { useMemo, useState } from "react";

import type { PortProtocol } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { formatCount } from "@/lib/format";
import {
  DEV_PORT_MAX,
  DEV_PORT_MIN,
  filterPorts,
  joinPortsToProcesses,
  type PortSortKey,
  type Sort,
  sortPorts,
  toggleSort,
} from "@/lib/systemTables";
import { useSystem } from "@/store/system";
import { SearchInput, Segmented, Switch } from "@/ui/controls";
import { Panel } from "@/ui/layout";
import { VirtualList } from "@/ui/VirtualList";

import { ManagedStrip } from "./ManagedStrip";
import { PORT_COLUMNS, PortRowView } from "./PortRowView";
import { SortHeader } from "./SortHeader";
import { SystemToolbar } from "./SystemToolbar";
import { useSystemData } from "./useSystemData";

const ROW_HEIGHT = 30;
const NUMERIC: PortSortKey[] = ["local_port", "pid"];

export function PortsSlide() {
  const t = useT();
  const language = useLanguage();
  useSystemData("all");
  const ports = useSystem((state) => state.ports);
  const processes = useSystem((state) => state.processes);
  const [listeningOnly, setListeningOnly] = useState(false);
  const [developerOnly, setDeveloperOnly] = useState(false);
  const [protocol, setProtocol] = useState<PortProtocol | "all">("all");
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<Sort<PortSortKey>>({ key: "local_port", direction: "asc" });

  const joined = useMemo(() => joinPortsToProcesses(ports, processes), [ports, processes]);
  const owners = useMemo(
    () => new Map(processes.map((process) => [process.pid, process])),
    [processes],
  );
  const rows = useMemo(
    () => sortPorts(filterPorts(joined, { listeningOnly, developerOnly, protocol, query }), sort),
    [joined, listeningOnly, developerOnly, protocol, query, sort],
  );
  const onSort = (key: PortSortKey) => setSort((current) => toggleSort(current, key, NUMERIC));

  return (
    <div className="flex h-full min-h-0 flex-col gap-3">
      <SystemToolbar part="all" />
      <ManagedStrip />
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
        <Switch
          label={t("system.filter.developer", { min: DEV_PORT_MIN, max: DEV_PORT_MAX })}
          checked={developerOnly}
          help="system.devPorts"
          onChange={setDeveloperOnly}
        />
        <span className="num text-[length:var(--text-xs)] text-fg-3" data-testid="port-count">
          {t("system.rows", {
            shown: formatCount(rows.length, language),
            total: formatCount(ports.length, language),
          })}
        </span>
      </div>
      <Panel
        className="flex min-h-[320px] flex-1 flex-col overflow-x-auto"
        bodyClassName="flex min-h-0 min-w-[700px] flex-1 flex-col gap-0 p-0"
      >
        <div role="row" className={`data-head ${PORT_COLUMNS}`}>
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
          <span role="columnheader" className="text-right">
            {t("system.column.actions")}
          </span>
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
              return (
                <PortRowView
                  // The index only disambiguates sockets that are otherwise identical.
                  key={`${port.protocol}-${port.local_address}-${port.local_port}-${port.pid}-${index}`}
                  port={port}
                  owner={port.pid === null ? undefined : owners.get(port.pid)}
                />
              );
            }}
          />
        )}
      </Panel>
    </div>
  );
}
