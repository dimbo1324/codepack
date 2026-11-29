import { useState } from "react";

import type { PathEntry } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { hasPathProblem } from "@/lib/environment";
import { formatCount } from "@/lib/format";
import { Switch } from "@/ui/controls";
import { Badge, Panel, Stat, StatRow } from "@/ui/layout";
import { RevealButton } from "@/ui/RevealButton";

import { EnvironmentFrame } from "./EnvironmentFrame";

const COLUMNS = "grid-cols-[48px_minmax(220px,1fr)_210px_28px]";

export function PathSlide() {
  const [problemsOnly, setProblemsOnly] = useState(false);
  return (
    <EnvironmentFrame>
      {(report) => (
        <PathList
          entries={report.path_entries}
          problemsOnly={problemsOnly}
          onProblemsOnly={setProblemsOnly}
        />
      )}
    </EnvironmentFrame>
  );
}

interface PathListProps {
  entries: PathEntry[];
  problemsOnly: boolean;
  onProblemsOnly(value: boolean): void;
}

function PathList({ entries, problemsOnly, onProblemsOnly }: PathListProps) {
  const t = useT();
  const language = useLanguage();
  const numbered = entries.map((entry, index) => ({ entry, position: index + 1 }));
  const rows = problemsOnly ? numbered.filter(({ entry }) => hasPathProblem(entry)) : numbered;
  const missing = entries.filter((entry) => !entry.exists).length;
  const duplicates = entries.filter((entry) => entry.duplicate).length;

  return (
    <>
      <StatRow>
        <Stat label={t("env.path.entries")} value={formatCount(entries.length, language)} />
        <Stat
          label={t("env.path.missing")}
          value={formatCount(missing, language)}
          tone={missing > 0 ? "warning" : "neutral"}
        />
        <Stat
          label={t("env.path.duplicates")}
          value={formatCount(duplicates, language)}
          tone={duplicates > 0 ? "warning" : "neutral"}
        />
      </StatRow>
      <Switch
        label={t("env.path.problemsOnly")}
        hint={t("env.path.orderNote")}
        checked={problemsOnly}
        onChange={onProblemsOnly}
      />
      <Panel bodyClassName="gap-0 p-0">
        <div role="table" aria-label={t("env.path")} className="overflow-x-auto">
          <div role="row" className={`data-head ${COLUMNS}`}>
            <span role="columnheader">#</span>
            <span role="columnheader">{t("env.column.folder")}</span>
            <span role="columnheader">{t("env.column.status")}</span>
            <span />
          </div>
          {rows.length === 0 && (
            <p className="p-4 text-[length:var(--text-sm)] text-fg-3">{t("system.empty")}</p>
          )}
          {rows.map(({ entry, position }) => (
            <div
              role="row"
              key={position}
              data-testid="path-row"
              className={`data-row ${COLUMNS}`}
            >
              <span className="cell num text-fg-3">{position}</span>
              <span
                className="cell num selectable text-[length:var(--text-xs)]"
                title={entry.path}
              >
                {entry.path}
              </span>
              <span className="cell flex gap-1">
                {!entry.exists && <Badge tone="danger">{t("env.path.isMissing")}</Badge>}
                {entry.duplicate && <Badge tone="warning">{t("env.path.isDuplicate")}</Badge>}
                {!hasPathProblem(entry) && <Badge tone="success">{t("env.path.ok")}</Badge>}
              </span>
              <span>{entry.exists && <RevealButton path={entry.path} />}</span>
            </div>
          ))}
        </div>
      </Panel>
    </>
  );
}
