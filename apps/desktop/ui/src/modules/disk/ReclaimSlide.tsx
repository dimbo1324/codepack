import { useLanguage, useT } from "@/i18n/useT";
import { categoryLabel, entryPath, groupReclaimable } from "@/lib/disk";
import { formatBytes, formatCount } from "@/lib/format";
import { Callout, Panel, Stat, StatRow } from "@/ui/layout";
import { RevealButton } from "@/ui/RevealButton";

import { ReadOnlyNote, RequireReport, ScanStatus } from "./ScanStatus";

export function ReclaimSlide() {
  const t = useT();
  const language = useLanguage();

  return (
    <div className="flex flex-col gap-4">
      <ReadOnlyNote />
      <ScanStatus />
      <RequireReport>
        {(report) => {
          const groups = groupReclaimable(report.reclaimable);
          const total = groups.reduce((sum, group) => sum + group.bytes, 0);
          return (
            <>
              <Callout>{t("disk.reclaim.note")}</Callout>
              <StatRow>
                <Stat
                  label={t("disk.reclaim.total")}
                  value={formatBytes(total)}
                  tone="accent"
                  hint={report.root}
                />
                <Stat
                  label={t("disk.reclaim.directories")}
                  value={formatCount(report.reclaimable.length, language)}
                />
              </StatRow>
              {groups.length === 0 && (
                <p className="text-[length:var(--text-sm)] text-fg-3">{t("disk.reclaim.empty")}</p>
              )}
              {groups.map((group) => (
                <Panel
                  key={group.category}
                  title={categoryLabel(t, group.category)}
                  subtitle={t("disk.reclaim.groupSummary", {
                    size: formatBytes(group.bytes),
                    files: formatCount(group.files, language),
                  })}
                >
                  <ul className="flex flex-col">
                    {group.items.map((item) => {
                      const path = entryPath(report.root, item.path);
                      return (
                        <li
                          key={item.path}
                          className="flex items-center gap-3 border-b border-line py-1 text-[length:var(--text-sm)]"
                        >
                          <span
                            className="num selectable min-w-0 flex-1 truncate text-[length:var(--text-xs)]"
                            title={path}
                          >
                            {path}
                          </span>
                          <span className="num w-24 text-right">{formatBytes(item.bytes)}</span>
                          <RevealButton path={path} />
                        </li>
                      );
                    })}
                  </ul>
                </Panel>
              ))}
            </>
          );
        }}
      </RequireReport>
    </div>
  );
}
