import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatCount, formatPercent, formatRate } from "@/lib/format";
import { isHeavyCpu, isHeavyDisk, isHeavyMemory } from "@/lib/heavy";
import { targetOf } from "@/lib/processes";
import type { ProcessRow } from "@/lib/systemTables";

import { HeavyValue } from "./HeavyValue";
import { ProcessActionButton } from "./ProcessActionButton";

export const PROCESS_COLUMNS =
  "grid-cols-[28px_minmax(130px,1.2fr)_50px_50px_52px_78px_88px_88px_42px_42px_minmax(56px,1.4fr)]";

export function ProcessRowView({ process, focused }: { process: ProcessRow; focused: boolean }) {
  const t = useT();
  const language = useLanguage();
  const none = t("common.none");
  const target = targetOf(process);
  const rate = (value: number | null) =>
    value === null ? (
      none
    ) : (
      <HeavyValue heavy={isHeavyDisk(value)}>{formatRate(value, language)}</HeavyValue>
    );

  return (
    <div
      role="row"
      className={`data-row ${PROCESS_COLUMNS}`}
      data-testid="process-row"
      data-pid={process.pid}
      data-focused={focused}
    >
      <span className="flex justify-center">
        <ProcessActionButton target={target} />
      </span>
      <span className="cell font-medium" title={process.name}>
        {process.name}
      </span>
      <span className="cell num text-right">{process.pid}</span>
      <span className="cell num text-right text-fg-2">{process.parent_pid ?? none}</span>
      <span className="cell num text-right">
        {process.cpu_percent === null ? (
          none
        ) : (
          <HeavyValue heavy={isHeavyCpu(process.cpu_percent)}>
            {formatPercent(process.cpu_percent, language)}
          </HeavyValue>
        )}
      </span>
      <span className="cell num text-right">
        {process.memory_bytes === null ? (
          none
        ) : (
          <HeavyValue heavy={isHeavyMemory(process.memory_bytes)}>
            {formatBytes(process.memory_bytes, language)}
          </HeavyValue>
        )}
      </span>
      <span className="cell num text-right text-fg-2">{rate(process.disk_read_per_sec)}</span>
      <span className="cell num text-right text-fg-2">{rate(process.disk_write_per_sec)}</span>
      <span className="cell num text-right text-fg-2">
        {formatCount(process.connections, language)}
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
}
