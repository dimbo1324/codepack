import { useLanguage, useT } from "@/i18n/useT";
import { entryPath } from "@/lib/disk";
import { formatBytes, formatCount } from "@/lib/format";
import { Panel } from "@/ui/layout";
import { RevealButton } from "@/ui/RevealButton";

import { ReadOnlyNote, RequireReport, ScanStatus } from "./ScanStatus";

export function LargestSlide() {
  const t = useT();
  const language = useLanguage();

  return (
    <div className="flex flex-col gap-4">
      <ReadOnlyNote />
      <ScanStatus />
      <RequireReport>
        {(report) => (
          <Panel
            title={t("disk.largest.title")}
            subtitle={t("disk.largest.subtitle", {
              count: formatCount(report.largest_files.length, language),
              root: report.root,
            })}
          >
            {report.largest_files.length === 0 ? (
              <p className="text-[length:var(--text-sm)] text-fg-3">{t("disk.breakdown.empty")}</p>
            ) : (
              <ol className="flex flex-col">
                {report.largest_files.map((entry) => {
                  const path = entryPath(report.root, entry.path);
                  return (
                    <li
                      key={entry.path}
                      data-testid="disk-file"
                      className="flex items-center gap-3 border-b border-line py-1 text-[length:var(--text-sm)]"
                    >
                      <span
                        className="num selectable min-w-0 flex-1 truncate text-[length:var(--text-xs)]"
                        title={path}
                      >
                        {path}
                      </span>
                      <span className="num w-24 text-right">
                        {formatBytes(entry.bytes, language)}
                      </span>
                      <RevealButton path={path} />
                    </li>
                  );
                })}
              </ol>
            )}
          </Panel>
        )}
      </RequireReport>
    </div>
  );
}
