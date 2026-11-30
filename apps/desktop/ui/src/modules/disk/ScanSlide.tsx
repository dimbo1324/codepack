import { ChevronRight, File, Folder, FolderSearch } from "lucide-react";

import type { DiskEntry, DiskReport } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { entryPath } from "@/lib/disk";
import { formatBytes, formatCount, formatPercent, percent } from "@/lib/format";
import { baseName } from "@/lib/paths";
import { chooseAndScan, drillInto, showTrail, useDisk } from "@/store/disk";
import { Panel, Stat, StatRow } from "@/ui/layout";
import { RevealButton } from "@/ui/RevealButton";

import { ReadOnlyNote, RequireReport, ScanStatus } from "./ScanStatus";

export function ScanSlide() {
  const t = useT();
  const running = useDisk((state) => state.running);
  const hasReport = useDisk((state) => state.trail.length > 0);

  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <ReadOnlyNote />
        <button
          type="button"
          className="btn btn-primary"
          disabled={running}
          onClick={() => void chooseAndScan()}
        >
          <FolderSearch className="size-3.5" aria-hidden />
          {t("disk.scan.choose")}
        </button>
      </div>
      <ScanStatus />
      {(hasReport || !running) && (
        <RequireReport>{(report) => <Breakdown report={report} />}</RequireReport>
      )}
    </div>
  );
}

function Breakdown({ report }: { report: DiskReport }) {
  const t = useT();
  const language = useLanguage();
  const largest = report.children.reduce((max, entry) => Math.max(max, entry.bytes), 0);

  return (
    <>
      <Trail />
      <StatRow>
        <Stat
          label={t("disk.stat.size")}
          value={formatBytes(report.total_bytes, language)}
          tone="accent"
        />
        <Stat label={t("disk.stat.files")} value={formatCount(report.total_files, language)} />
        <Stat
          label={t("disk.stat.unreadable")}
          value={formatCount(report.unreadable, language)}
          tone={report.unreadable > 0 ? "warning" : "neutral"}
          help="disk.unreadable"
        />
        <Stat
          label={t("disk.stat.links")}
          value={formatCount(report.skipped_links, language)}
          help="disk.links"
        />
      </StatRow>
      <Panel title={t("disk.breakdown.title")} help="disk.breakdown">
        {report.children.length === 0 ? (
          <p className="text-[length:var(--text-sm)] text-fg-3">{t("disk.breakdown.empty")}</p>
        ) : (
          <ol className="flex flex-col gap-1">
            {report.children.map((entry) => (
              <ChildRow
                key={entry.path}
                entry={entry}
                path={entryPath(report.root, entry.path)}
                bar={percent(entry.bytes, largest)}
                share={formatPercent(percent(entry.bytes, report.total_bytes), language)}
              />
            ))}
          </ol>
        )}
      </Panel>
    </>
  );
}

function Trail() {
  const t = useT();
  const trail = useDisk((state) => state.trail);
  const running = useDisk((state) => state.running);
  return (
    <nav aria-label={t("disk.trail")} className="flex flex-wrap items-center gap-1">
      {trail.map((step, index) => {
        const root = step.report.root;
        const current = index === trail.length - 1;
        return (
          <span key={`${root}-${index}`} className="flex min-w-0 items-center gap-1">
            {index > 0 && <ChevronRight className="size-3 shrink-0 text-fg-3" aria-hidden />}
            <button
              type="button"
              className="btn btn-sm num max-w-[320px] truncate"
              aria-current={current ? "location" : undefined}
              disabled={current || running}
              title={root}
              onClick={() => showTrail(index)}
            >
              {index === 0 ? root : baseName(root)}
            </button>
          </span>
        );
      })}
    </nav>
  );
}

interface ChildRowProps {
  entry: DiskEntry;
  path: string;
  bar: number;
  share: string;
}

function ChildRow({ entry, path, bar, share }: ChildRowProps) {
  const t = useT();
  const language = useLanguage();
  const running = useDisk((state) => state.running);
  const name = baseName(entry.path) || entry.path;
  const Icon = entry.is_dir ? Folder : File;
  const body = (
    <>
      <span className="flex items-center gap-2 text-[length:var(--text-sm)]">
        <Icon className="size-3.5 shrink-0 text-fg-3" aria-hidden />
        <span className="min-w-0 flex-1 truncate font-medium">{name}</span>
        <span className="num text-[length:var(--text-2xs)] text-fg-3">
          {t("disk.files", { count: formatCount(entry.files, language) })}
        </span>
        <span className="num w-14 text-right text-[length:var(--text-xs)] text-fg-2">{share}</span>
        <span className="num w-24 text-right">{formatBytes(entry.bytes, language)}</span>
      </span>
      <span className="progress-track">
        <span className="progress-fill block" style={{ width: `${bar}%` }} />
      </span>
    </>
  );

  return (
    <li className="flex items-center gap-2" data-testid="disk-child">
      {entry.is_dir ? (
        <button
          type="button"
          className="flex min-w-0 flex-1 flex-col gap-1 rounded-[var(--radius-sm)] px-2 py-1 text-left hover:bg-surface-2"
          title={t("disk.breakdown.open", { name })}
          disabled={running}
          onClick={() => void drillInto(path)}
        >
          {body}
        </button>
      ) : (
        <div className="flex min-w-0 flex-1 flex-col gap-1 px-2 py-1">{body}</div>
      )}
      <RevealButton path={path} />
    </li>
  );
}
