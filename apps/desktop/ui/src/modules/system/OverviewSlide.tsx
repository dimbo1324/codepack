import { useMemo } from "react";

import { useLanguage, useT } from "@/i18n/useT";
import { formatCount } from "@/lib/format";
import { summarizeSnapshot } from "@/lib/systemTables";
import { useSystem } from "@/store/system";
import { Stat, StatRow } from "@/ui/layout";

import { ManagedStrip } from "./ManagedStrip";
import { SlowPanel } from "./SlowPanel";
import { SystemHeader } from "./SystemHeader";
import { SystemToolbar } from "./SystemToolbar";
import { useSystemData } from "./useSystemData";

export function OverviewSlide() {
  const t = useT();
  const language = useLanguage();
  useSystemData("all");
  const processes = useSystem((state) => state.processes);
  const ports = useSystem((state) => state.ports);
  const summary = useMemo(() => summarizeSnapshot({ processes, ports }), [processes, ports]);

  return (
    <div className="flex flex-col gap-4">
      <SystemToolbar part="all" />
      <ManagedStrip />
      <SystemHeader />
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
      <SlowPanel />
    </div>
  );
}
