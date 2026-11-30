import { EyeOff } from "lucide-react";
import { useState } from "react";

import type { EnvVar } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { filterVariables } from "@/lib/environment";
import { formatCount } from "@/lib/format";
import { SearchInput } from "@/ui/controls";
import { HelpHint } from "@/ui/HelpHint";
import { Panel } from "@/ui/layout";

import { EnvironmentFrame } from "./EnvironmentFrame";

const COLUMNS = "grid-cols-[minmax(180px,1fr)_minmax(220px,2.5fr)_90px]";

export function VariablesSlide() {
  const [query, setQuery] = useState("");
  return (
    <EnvironmentFrame>
      {(report) => <Variables variables={report.variables} query={query} onQuery={setQuery} />}
    </EnvironmentFrame>
  );
}

interface VariablesProps {
  variables: EnvVar[];
  query: string;
  onQuery(query: string): void;
}

function Variables({ variables, query, onQuery }: VariablesProps) {
  const t = useT();
  const language = useLanguage();
  const rows = filterVariables(variables, query);

  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        <SearchInput
          value={query}
          onChange={onQuery}
          placeholder={t("env.search")}
          clearLabel={t("common.clear")}
        />
        <HelpHint topic="env.masked" about={t("env.masked")} />
        <span className="num text-[length:var(--text-xs)] text-fg-3" data-testid="variable-count">
          {t("system.rows", {
            shown: formatCount(rows.length, language),
            total: formatCount(variables.length, language),
          })}
        </span>
      </div>
      <Panel bodyClassName="gap-0 p-0">
        <div role="table" aria-label={t("env.variables")} className="overflow-x-auto">
          <div role="row" className={`data-head ${COLUMNS}`}>
            <span role="columnheader">{t("env.column.variable")}</span>
            <span role="columnheader">{t("env.column.value")}</span>
            <span />
          </div>
          {rows.length === 0 && (
            <p className="p-4 text-[length:var(--text-sm)] text-fg-3">{t("system.empty")}</p>
          )}
          {rows.map((variable) => (
            <div
              role="row"
              key={variable.name}
              data-testid="variable-row"
              className={`data-row ${COLUMNS}`}
            >
              <span className="cell num selectable font-medium" title={variable.name}>
                {variable.name}
              </span>
              <span
                className="cell num selectable text-[length:var(--text-xs)] text-fg-2"
                title={variable.value}
              >
                {variable.value}
              </span>
              <span className="cell">
                {variable.masked && (
                  <span className="badge badge-warning">
                    <EyeOff className="size-3" aria-hidden />
                    {t("env.masked")}
                  </span>
                )}
              </span>
            </div>
          ))}
        </div>
      </Panel>
    </>
  );
}
