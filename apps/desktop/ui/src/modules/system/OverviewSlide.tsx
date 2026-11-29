import { useMemo } from "react";

import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatCount, percent } from "@/lib/format";
import { summarizeSnapshot } from "@/lib/systemTables";
import { navigate } from "@/store/navigation";
import { focusProcess, useSystem } from "@/store/system";
import { Panel, Stat, StatRow } from "@/ui/layout";

import { SystemToolbar } from "./SystemToolbar";
import { useSystemData } from "./useSystemData";

export function OverviewSlide() {
  const t = useT();
  const language = useLanguage();
  useSystemData("all");
  const processes = useSystem((state) => state.processes);
  const ports = useSystem((state) => state.ports);
  const summary = useMemo(() => summarizeSnapshot({ processes, ports }), [processes, ports]);
  const largest = summary.topByMemory[0]?.memory_bytes ?? 0;

  return (
    <div className="flex flex-col gap-4">
      <SystemToolbar part="all" />
      <StatRow>
        <Stat label={t("system.stat.processes")} value={formatCount(summary.processes, language)} />
        <Stat
          label={t("system.stat.listening")}
          value={formatCount(summary.listeningTcp, language)}
          tone="accent"
        />
        <Stat
          label={t("system.stat.established")}
          value={formatCount(summary.established, language)}
        />
        <Stat label={t("system.stat.udp")} value={formatCount(summary.udp, language)} />
      </StatRow>
      <Panel title={t("system.topMemory")}>
        <ol className="flex flex-col gap-2">
          {summary.topByMemory.map((process) => (
            <li key={process.pid}>
              <button
                type="button"
                className="flex w-full flex-col gap-1 rounded-[var(--radius-sm)] px-2 py-1.5 text-left hover:bg-surface-2"
                title={t("system.jumpToProcess", { pid: process.pid })}
                onClick={() => {
                  focusProcess(process.pid);
                  navigate("system", "processes");
                }}
              >
                <span className="flex items-center gap-2 text-[length:var(--text-sm)]">
                  <span className="min-w-0 flex-1 truncate font-medium">{process.name}</span>
                  <span className="num text-[length:var(--text-2xs)] text-fg-3">
                    PID {process.pid}
                  </span>
                  <span className="num w-24 text-right">
                    {formatBytes(process.memory_bytes ?? 0)}
                  </span>
                </span>
                <span className="progress-track">
                  <span
                    className="progress-fill block"
                    style={{ width: `${percent(process.memory_bytes ?? 0, largest)}%` }}
                  />
                </span>
              </button>
            </li>
          ))}
        </ol>
      </Panel>
    </div>
  );
}
