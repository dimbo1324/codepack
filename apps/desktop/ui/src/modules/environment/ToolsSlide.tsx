import type { ToolStatus } from "@/api/types";
import { useT } from "@/i18n/useT";
import { Badge, Panel, type Tone } from "@/ui/layout";
import { RevealButton } from "@/ui/RevealButton";

import { EnvironmentFrame } from "./EnvironmentFrame";

const COLUMNS = "grid-cols-[minmax(120px,1fr)_110px_minmax(120px,1fr)_minmax(160px,2fr)_28px]";

const TONES: Record<ToolStatus, Tone> = {
  found: "success",
  missing: "neutral",
  error: "danger",
  timeout: "warning",
};

export function ToolsSlide() {
  const t = useT();
  const none = t("common.none");

  return (
    <EnvironmentFrame>
      {(report) => (
        <Panel bodyClassName="gap-0 p-0">
          <div role="table" aria-label={t("env.tools")} className="overflow-x-auto">
            <div role="row" className={`data-head ${COLUMNS}`}>
              <span role="columnheader">{t("env.column.tool")}</span>
              <span role="columnheader">{t("env.column.status")}</span>
              <span role="columnheader">{t("env.column.version")}</span>
              <span role="columnheader">{t("env.column.location")}</span>
              <span />
            </div>
            {report.tools.map((tool) => (
              <div
                role="row"
                key={tool.id}
                data-testid="tool-row"
                className={`data-row ${COLUMNS}`}
              >
                <span className="cell font-medium">{tool.name}</span>
                <span className="cell">
                  <Badge tone={TONES[tool.status]}>{t(`env.status.${tool.status}`)}</Badge>
                </span>
                <span className="cell num selectable" title={tool.version ?? undefined}>
                  {tool.version ?? none}
                </span>
                <span
                  className="cell num selectable text-[length:var(--text-xs)] text-fg-3"
                  title={tool.path ?? undefined}
                >
                  {tool.path ?? none}
                </span>
                <span>{tool.path && <RevealButton path={tool.path} />}</span>
              </div>
            ))}
          </div>
        </Panel>
      )}
    </EnvironmentFrame>
  );
}
