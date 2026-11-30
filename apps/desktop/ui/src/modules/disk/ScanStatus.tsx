import { Eye, FolderSearch, Square } from "lucide-react";
import type { ReactNode } from "react";

import type { DiskReport } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { describeCommandError, eventFailure } from "@/lib/commandErrors";
import { formatCount } from "@/lib/format";
import { cancelScan, chooseAndScan, currentStep, useDisk } from "@/store/disk";
import { navigate } from "@/store/navigation";
import { HelpHint } from "@/ui/HelpHint";
import { Callout, EmptyState, Panel, ProgressBar } from "@/ui/layout";

export function ReadOnlyNote() {
  const t = useT();
  return (
    <p className="flex items-center gap-1.5 text-[length:var(--text-xs)] text-fg-3">
      <Eye className="size-3.5 text-accent" aria-hidden />
      {t("disk.readOnly")}
      <HelpHint topic="disk.readOnly" about={t("disk.readOnly")} />
    </p>
  );
}

/** The running scan with its cancel button, and how the last one ended. */
export function ScanStatus() {
  const t = useT();
  const language = useLanguage();
  const running = useDisk((state) => state.running);
  const cancelling = useDisk((state) => state.cancelling);
  const filesSeen = useDisk((state) => state.filesSeen);
  const scanRoot = useDisk((state) => state.scanRoot);
  const cancelled = useDisk((state) => state.cancelled);
  const error = useDisk((state) => state.error);
  const errorCode = useDisk((state) => state.errorCode);
  const partial = useDisk((state) => currentStep(state)?.partial ?? false);

  return (
    <>
      {running && (
        <div className="flex flex-col gap-2" data-testid="disk-progress">
          <div className="flex flex-wrap items-center gap-3">
            <span className="num min-w-0 flex-1 truncate text-[length:var(--text-xs)] text-fg-2">
              {t("disk.scan.running", {
                root: scanRoot ?? "",
                count: formatCount(filesSeen, language),
              })}
            </span>
            <button
              type="button"
              className="btn btn-danger btn-sm"
              disabled={cancelling}
              onClick={() => void cancelScan()}
            >
              <Square className="size-3" aria-hidden />
              {cancelling ? t("export.cancelling") : t("export.cancel")}
            </button>
          </div>
          <ProgressBar value={null} label={t("disk.scan.progress")} />
        </div>
      )}
      {!running && error && (
        <Callout tone="danger">
          {t("disk.scan.failed")}
          <span className="num selectable ml-2 text-[length:var(--text-xs)] text-fg-3">
            {describeCommandError(t, eventFailure({ error, error_code: errorCode }))}
          </span>
        </Callout>
      )}
      {!running && cancelled && <Callout tone="warning">{t("disk.scan.cancelled")}</Callout>}
      {!running && partial && <Callout tone="warning">{t("disk.scan.partial")}</Callout>}
    </>
  );
}

/** Renders a slide's body only once there is a report to describe. */
export function RequireReport({ children }: { children(report: DiskReport): ReactNode }) {
  const t = useT();
  const step = useDisk(currentStep);
  const running = useDisk((state) => state.running);
  if (step) return <>{children(step.report)}</>;
  return (
    <Panel>
      <EmptyState
        icon={FolderSearch}
        title={t("disk.scan.none")}
        text={t("disk.scan.noneText")}
        action={
          <button
            type="button"
            className="btn btn-primary"
            disabled={running}
            onClick={() => {
              void chooseAndScan();
              navigate("disk", "scan");
            }}
          >
            {t("disk.scan.choose")}
          </button>
        }
      />
    </Panel>
  );
}
