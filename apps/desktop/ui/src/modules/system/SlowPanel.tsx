import { Lock } from "lucide-react";
import { useMemo } from "react";

import type { ProcessSample } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatPercent, percent } from "@/lib/format";
import { isHeavyCpu, isHeavyMemory } from "@/lib/heavy";
import { processKey, targetOf } from "@/lib/processes";
import { summarizeSnapshot } from "@/lib/systemTables";
import { navigate } from "@/store/navigation";
import { focusProcess, useSystem } from "@/store/system";
import { Panel } from "@/ui/layout";

import { HeavyValue } from "./HeavyValue";
import { ProcessActionButton } from "./ProcessActionButton";

export function SlowPanel() {
  const t = useT();
  const language = useLanguage();
  const processes = useSystem((state) => state.processes);
  const { topByCpu, topByMemory } = useMemo(
    () => summarizeSnapshot({ processes, ports: [] }),
    [processes],
  );
  const measured = processes.some((process) => process.cpu_percent !== null);
  const largestMemory = topByMemory[0]?.memory_bytes ?? 0;
  const largestCpu = topByCpu[0]?.cpu_percent ?? 0;

  return (
    <Panel title={t("system.slow.title")} subtitle={t("system.slow.subtitle")}>
      <div className="grid gap-4 lg:grid-cols-2">
        <TopList
          title={t("system.slow.byCpu")}
          empty={measured ? t("system.slow.idle") : t("system.measuring")}
          items={topByCpu}
          share={(process) => percent(process.cpu_percent ?? 0, largestCpu)}
          value={(process) => (
            <HeavyValue heavy={isHeavyCpu(process.cpu_percent)}>
              {formatPercent(process.cpu_percent ?? 0, language)}
            </HeavyValue>
          )}
        />
        <TopList
          title={t("system.slow.byMemory")}
          empty={t("system.empty")}
          items={topByMemory}
          share={(process) => percent(process.memory_bytes ?? 0, largestMemory)}
          value={(process) => (
            <HeavyValue heavy={isHeavyMemory(process.memory_bytes)}>
              {formatBytes(process.memory_bytes ?? 0)}
            </HeavyValue>
          )}
        />
      </div>
    </Panel>
  );
}

interface TopListProps {
  title: string;
  empty: string;
  items: ProcessSample[];
  share(process: ProcessSample): number;
  value(process: ProcessSample): React.ReactNode;
}

function TopList({ title, empty, items, share, value }: TopListProps) {
  const t = useT();
  return (
    <div className="flex min-w-0 flex-col gap-1.5">
      <h4 className="eyebrow">{title}</h4>
      {items.length === 0 ? (
        <p className="text-[length:var(--text-sm)] text-fg-3">{empty}</p>
      ) : (
        <ol className="flex flex-col gap-1" aria-label={title}>
          {items.map((process) => {
            const target = targetOf(process);
            return (
              <li
                key={processKey(process.pid, process.started_at_ms)}
                className="flex items-center gap-2"
              >
                <button
                  type="button"
                  className="flex min-w-0 flex-1 flex-col gap-1 rounded-[var(--radius-sm)] px-2 py-1 text-left hover:bg-surface-2"
                  title={t("system.jumpToProcess", { pid: process.pid })}
                  onClick={() => {
                    focusProcess(process.pid);
                    navigate("system", "processes");
                  }}
                >
                  <span className="flex items-center gap-2 text-[length:var(--text-sm)]">
                    {target.protection && (
                      <Lock className="size-3 shrink-0 text-fg-3" aria-hidden />
                    )}
                    <span className="min-w-0 flex-1 truncate font-medium">{process.name}</span>
                    <span className="num text-[length:var(--text-2xs)] text-fg-3">
                      PID {process.pid}
                    </span>
                    <span className="num w-20 text-right">{value(process)}</span>
                  </span>
                  <span className="progress-track">
                    <span
                      className="progress-fill block"
                      style={{ width: `${share(process)}%` }}
                    />
                  </span>
                </button>
                <ProcessActionButton target={target} />
              </li>
            );
          })}
        </ol>
      )}
    </div>
  );
}
