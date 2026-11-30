import { Eye, Loader2, RefreshCw, Wrench } from "lucide-react";
import { type ReactNode, useEffect } from "react";

import type { EnvironmentReport } from "@/api/types";
import { useT } from "@/i18n/useT";
import { useSlideActive } from "@/modules/slideContext";
import { loadEnvironmentReport, useEnvironment } from "@/store/environment";
import { HelpHint } from "@/ui/HelpHint";
import { EmptyState, Panel } from "@/ui/layout";

/** What every Environment slide shares: loading on first show, the refresh button, and
 * the states before there is a report. */
export function EnvironmentFrame({ children }: { children(report: EnvironmentReport): ReactNode }) {
  const t = useT();
  const active = useSlideActive();
  const report = useEnvironment((state) => state.report);
  const loading = useEnvironment((state) => state.loading);
  const loaded = useEnvironment((state) => state.loaded);

  useEffect(() => {
    if (active && !loaded) void loadEnvironmentReport();
  }, [active, loaded]);

  return (
    <div className="flex h-full min-h-0 flex-col gap-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="flex items-center gap-1.5 text-[length:var(--text-xs)] text-fg-3">
          <Eye className="size-3.5 text-accent" aria-hidden />
          {t("env.readOnly")}
          <HelpHint topic="env.readOnly" about={t("env.readOnly")} />
        </p>
        <div className="flex items-center gap-3">
          {report && (
            <span className="num text-[length:var(--text-2xs)] text-fg-3">
              {t("env.platform", { os: report.os, arch: report.arch })}
            </span>
          )}
          <button
            type="button"
            className="btn btn-sm"
            disabled={loading}
            onClick={() => void loadEnvironmentReport()}
          >
            {loading ? (
              <Loader2 className="spin size-3" aria-hidden />
            ) : (
              <RefreshCw className="size-3" aria-hidden />
            )}
            {t("common.refresh")}
          </button>
        </div>
      </div>
      {report ? (
        children(report)
      ) : (
        <Panel>
          <EmptyState icon={Wrench} title={loading ? t("env.loading") : t("env.none")} />
        </Panel>
      )}
    </div>
  );
}
