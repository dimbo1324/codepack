import { ExternalLink, FolderOpen, Play, Square } from "lucide-react";
import { useEffect } from "react";

import { openFile, openResultLocation } from "@/api/client";
import type { PathStyle, SafetyMode, SingleFileFormat } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { singleFileFormIssues } from "@/lib/exportForm";
import { formatBytes, formatCount, percent } from "@/lib/format";
import { useArchiveRun } from "@/store/pack/archiveRun";
import { useSession } from "@/store/pack/session";
import {
  cancelSingleFile,
  chooseSingleFileTarget,
  refreshSingleFileTarget,
  resetSingleFileTarget,
  setSingleFileFormat,
  setSingleFilePathStyle,
  setSingleFileSafety,
  startSingleFile,
  useSingleFile,
} from "@/store/pack/singleFileRun";
import { reportError } from "@/store/toasts";
import { PathField, Segmented } from "@/ui/controls";
import { Callout, Field, Panel, ProgressBar, Stat, StatRow } from "@/ui/layout";

import { IssueList } from "./IssueList";

export function SingleFilePanel() {
  const t = useT();
  const language = useLanguage();
  const projectRoot = useSession((state) => state.project?.root ?? null);
  const saveDir = useSession((state) => state.saveDir);
  const archiveRunning = useArchiveRun((state) => state.running);
  const state = useSingleFile();

  useEffect(() => {
    if (projectRoot && saveDir) void refreshSingleFileTarget();
  }, [projectRoot, saveDir]);

  const issues = singleFileFormIssues({
    hasProject: projectRoot !== null,
    outputPath: state.target?.path ?? null,
    busy: state.running || archiveRunning,
  });
  const result = state.result;

  const reveal = (path: string, action: (target: string) => Promise<void>) =>
    void action(path).catch((error: unknown) => reportError("result.openFailed", error));

  return (
    <Panel title={t("export.mode.single")} subtitle={t("export.mode.single.hint")}>
      <div className="grid gap-4 lg:grid-cols-3">
        <Field label={t("onefile.format")}>
          <Segmented<SingleFileFormat>
            label={t("onefile.format")}
            value={state.format}
            showHint
            disabled={state.running}
            onChange={(value) => void setSingleFileFormat(value)}
            options={[
              { value: "md", label: t("onefile.format.md"), hint: t("onefile.format.md.hint") },
              { value: "txt", label: t("onefile.format.txt"), hint: t("onefile.format.txt.hint") },
            ]}
          />
        </Field>
        <Field label={t("onefile.paths")}>
          <Segmented<PathStyle>
            label={t("onefile.paths")}
            value={state.pathStyle}
            showHint
            disabled={state.running}
            onChange={setSingleFilePathStyle}
            options={[
              {
                value: "relative",
                label: t("onefile.paths.relative"),
                hint: t("onefile.paths.relative.hint"),
              },
              {
                value: "absolute",
                label: t("onefile.paths.absolute"),
                hint: t("onefile.paths.absolute.hint"),
              },
            ]}
          />
        </Field>
        <Field label={t("onefile.safety")}>
          <Segmented<SafetyMode>
            label={t("onefile.safety")}
            value={state.safetyMode}
            showHint
            disabled={state.running}
            onChange={setSingleFileSafety}
            options={(["full", "balanced", "safe"] as const).map((value) => ({
              value,
              label: t(`onefile.safety.${value}`),
              hint: t(`onefile.safety.${value}.hint`),
            }))}
          />
        </Field>
      </div>
      <PathField
        label={t("export.destination.file")}
        path={state.target?.path ?? null}
        placeholder={t("export.destination.loading")}
        changeLabel={t("export.destination.change")}
        onChange={() => void chooseSingleFileTarget()}
        resetLabel={state.target?.custom ? t("export.destination.reset") : undefined}
        onReset={state.target?.custom ? () => void resetSingleFileTarget() : undefined}
        note={state.target?.custom ? undefined : t("export.destination.default")}
        disabled={state.running}
      />
      <IssueList issues={issues.filter((issue) => issue !== "export.issue.running")} />
      <div className="flex flex-wrap items-center gap-2">
        {state.running ? (
          <button
            type="button"
            className="btn btn-danger"
            disabled={state.cancelling}
            onClick={() => void cancelSingleFile()}
          >
            <Square className="size-3.5" aria-hidden />
            {state.cancelling ? t("export.cancelling") : t("export.cancel")}
          </button>
        ) : (
          <button
            type="button"
            className="btn btn-primary"
            disabled={issues.length > 0}
            onClick={() => void startSingleFile()}
          >
            <Play className="size-3.5" aria-hidden />
            {t("onefile.start")}
          </button>
        )}
        {state.running && (
          <span
            className="num text-[length:var(--text-xs)] text-fg-2"
            data-testid="onefile-progress"
          >
            {state.total > 0
              ? t("onefile.running", { done: state.done, total: state.total })
              : t("onefile.preparing")}
          </span>
        )}
      </div>
      {state.running && (
        <ProgressBar
          value={state.total > 0 ? percent(state.done, state.total) : null}
          label={t("onefile.start")}
        />
      )}
      {result && !state.running && (
        <div className="flex flex-col gap-3" data-testid="onefile-result">
          {result.error ? (
            <Callout tone="danger">{result.error}</Callout>
          ) : result.cancelled ? (
            <Callout tone="warning">{t("onefile.cancelled")}</Callout>
          ) : (
            <Callout tone="success">{t("onefile.finished")}</Callout>
          )}
          <StatRow>
            <Stat
              label={t("onefile.result.files")}
              value={formatCount(result.files_written, language)}
            />
            <Stat label={t("onefile.result.size")} value={formatBytes(result.output_bytes)} />
            <Stat
              label={t("onefile.result.redacted")}
              value={result.redacted_substitutions}
              tone={result.redacted_substitutions > 0 ? "accent" : "neutral"}
            />
            <Stat
              label={t("onefile.result.skipped")}
              value={
                result.skipped_binary +
                result.skipped_too_large +
                result.skipped_unreadable +
                result.excluded_by_plan
              }
              hint={t("onefile.result.skippedDetail", {
                binary: result.skipped_binary,
                large: result.skipped_too_large,
                unreadable: result.skipped_unreadable,
                plan: result.excluded_by_plan,
              })}
            />
          </StatRow>
          {result.output_path && (
            <div className="flex flex-wrap items-center gap-2">
              <span
                className="num selectable min-w-0 flex-1 truncate text-[length:var(--text-xs)] text-fg-2"
                title={result.output_path}
              >
                {result.output_path}
              </span>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => reveal(result.output_path ?? "", openFile)}
              >
                <ExternalLink className="size-3" aria-hidden />
                {t("onefile.open")}
              </button>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => reveal(result.output_path ?? "", openResultLocation)}
              >
                <FolderOpen className="size-3" aria-hidden />
                {t("onefile.reveal")}
              </button>
            </div>
          )}
        </div>
      )}
    </Panel>
  );
}
