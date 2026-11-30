import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatPercent } from "@/lib/format";
import { totalCpuPercent, usedMemoryBytes } from "@/lib/systemTables";
import { HISTORY_LIMIT, useSystem } from "@/store/system";
import { Sparkline } from "@/ui/Sparkline";

/** The machine's processor and memory use, with how both have moved while homedeck has
 * been looking. */
export function SystemHeader() {
  const t = useT();
  const language = useLanguage();
  const processes = useSystem((state) => state.processes);
  const total = useSystem((state) => state.totalMemory);
  const available = useSystem((state) => state.availableMemory);
  const cpus = useSystem((state) => state.logicalCpus);
  const history = useSystem((state) => state.history);

  const cpu = totalCpuPercent(processes);
  const used = usedMemoryBytes(total, available);
  const cpuText = cpu === null ? t("system.measuring") : formatPercent(cpu, language);
  const memoryText =
    used === null || total === null
      ? t("common.none")
      : t("system.header.memoryOf", {
          used: formatBytes(used, language),
          total: formatBytes(total, language),
        });

  return (
    <div className="grid grid-cols-2 gap-3">
      <Gauge
        label={t("system.header.cpu")}
        value={cpuText}
        note={cpus === null ? undefined : t("system.header.cpus", { count: cpus })}
        values={history.map((sample) => sample.cpu)}
        chartLabel={t("system.header.cpuHistory", { value: cpuText })}
        testId="total-cpu"
      />
      <Gauge
        label={t("system.header.memory")}
        value={memoryText}
        values={history.map((sample) => sample.memory)}
        chartLabel={t("system.header.memoryHistory", { value: memoryText })}
        testId="total-memory"
      />
    </div>
  );
}

interface GaugeProps {
  label: string;
  value: string;
  note?: string;
  values: Array<number | null>;
  chartLabel: string;
  testId: string;
}

function Gauge({ label, value, note, values, chartLabel, testId }: GaugeProps) {
  return (
    <div className="flex min-w-0 flex-col gap-1 rounded-[var(--radius-md)] border border-line px-3 py-2">
      <div className="flex items-baseline justify-between gap-2">
        <span className="eyebrow truncate">{label}</span>
        {note && <span className="text-[length:var(--text-2xs)] text-fg-3">{note}</span>}
      </div>
      <span className="num truncate text-[length:var(--text-lg)] font-medium" data-testid={testId}>
        {value}
      </span>
      <Sparkline values={values} capacity={HISTORY_LIMIT} label={chartLabel} />
    </div>
  );
}
