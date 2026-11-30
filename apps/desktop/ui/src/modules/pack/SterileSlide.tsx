import { FolderOpen, Loader2, Play, Square } from "lucide-react";

import { openResultLocation } from "@/api/client";
import type { ArchiveFormat, SafetyMode, SanitizeFileOutcome, SanitizeOutcome } from "@/api/types";
import type { Translate } from "@/i18n/translate";
import { useLanguage, useT } from "@/i18n/useT";
import { describeCommandError, eventFailure } from "@/lib/commandErrors";
import { archiveFormatOptions, sterileFormIssues } from "@/lib/exportForm";
import { formatBytes, formatCount } from "@/lib/format";
import { useSession } from "@/store/pack/session";
import {
  cancelSterile,
  chooseSterileArchive,
  chooseSterileDestination,
  chooseSterileSource,
  resetSterileDestinations,
  setSterileArchiveEnabled,
  setSterileFormat,
  setSterileSafety,
  setSterileSource,
  startSterile,
  sterileTargets,
  useSterile,
} from "@/store/pack/sterileRun";
import { reportError } from "@/store/toasts";
import { PathField, Segmented, Switch } from "@/ui/controls";
import { Badge, Callout, Field, Panel, Stat, StatRow, type Tone } from "@/ui/layout";

import { IssueList } from "./export/IssueList";

const OUTCOME_TONE: Record<SanitizeOutcome, Tone> = {
  stripped_and_formatted: "success",
  stripped_only_no_formatter_found: "neutral",
  skipped_unsupported_language: "neutral",
  skipped_sensitive_or_redacted: "warning",
  error: "danger",
};

/** Proper nouns — a language, a formatter — stay as the backend sent them. */
function detailOf(t: Translate, file: SanitizeFileOutcome): string | null {
  switch (file.detail_kind) {
    case "formatted_by":
      return file.detail;
    case "no_formatter":
      return file.detail ? t("sterile.detail.noFormatter", { language: file.detail }) : null;
    case "unsupported_language":
      return t("sterile.detail.unsupportedLanguage");
    case "error":
      return file.detail;
    default:
      return null;
  }
}

export function SterileSlide() {
  const t = useT();
  const language = useLanguage();
  const state = useSterile();
  const saveDir = useSession((session) => session.saveDir);
  const projectRoot = useSession((session) => session.project?.root ?? null);
  const rarTool = useSession((session) => session.capabilities?.rar_tool ?? null);
  const targets = sterileTargets(state, saveDir);
  const issues = sterileFormIssues({
    source: state.source,
    destination: targets.destination,
    archiveEnabled: state.archiveEnabled,
    archivePath: targets.archive,
    format: state.format,
    rarTool,
    busy: state.running,
  });
  const result = state.result;
  const custom = state.destination !== null || state.archivePath !== null;

  const reveal = (path: string) =>
    void openResultLocation(path).catch((error: unknown) =>
      reportError("sterile.revealFailed", error),
    );

  return (
    <div className="flex flex-col gap-4">
      <Panel>
        <PathField
          label={t("sterile.source")}
          help="sterile.source"
          path={state.source}
          placeholder={t("sterile.source.missing")}
          changeLabel={state.source ? t("common.change") : t("common.choose")}
          onChange={() => void chooseSterileSource()}
          resetLabel={
            projectRoot && projectRoot !== state.source ? t("sterile.useProject") : undefined
          }
          onReset={
            projectRoot && projectRoot !== state.source
              ? () => setSterileSource(projectRoot)
              : undefined
          }
          disabled={state.running}
        />
        <PathField
          label={t("sterile.destination")}
          help="sterile.destination"
          path={targets.destination}
          placeholder={t("export.destination.loading")}
          changeLabel={t("common.change")}
          onChange={() => void chooseSterileDestination()}
          resetLabel={custom ? t("export.destination.reset") : undefined}
          onReset={custom ? resetSterileDestinations : undefined}
          disabled={state.running}
        />
        <Field label={t("sterile.safetyMode")} help="sterile.safety">
          <Segmented<SafetyMode>
            label={t("sterile.safetyMode")}
            value={state.safetyMode}
            disabled={state.running}
            onChange={setSterileSafety}
            options={(["safe", "balanced", "full"] as const).map((value) => ({
              value,
              label: t(`security.safeMode.${value}`),
            }))}
          />
        </Field>
        <Switch
          label={t("sterile.archive")}
          help="sterile.archive"
          checked={state.archiveEnabled}
          disabled={state.running}
          onChange={setSterileArchiveEnabled}
        />
        {state.archiveEnabled && (
          <div className="flex flex-col gap-3 border-l-2 border-line pl-4">
            <Field label={t("archive.format")} help="pack.archiveFormat">
              <Segmented<ArchiveFormat>
                label={t("archive.format")}
                value={state.format}
                disabled={state.running}
                onChange={setSterileFormat}
                options={archiveFormatOptions(rarTool).map((option) => ({
                  value: option.value,
                  label: t(option.labelKey),
                  disabled: option.disabled,
                }))}
              />
            </Field>
            <PathField
              label={t("export.destination.file")}
              path={targets.archive}
              placeholder={t("export.destination.loading")}
              changeLabel={t("common.change")}
              onChange={() => void chooseSterileArchive()}
              disabled={state.running}
            />
          </div>
        )}
        <IssueList issues={issues.filter((issue) => issue !== "export.issue.running")} />
        <div className="flex flex-wrap items-center gap-2">
          {state.running ? (
            <>
              <button type="button" className="btn btn-danger" onClick={() => void cancelSterile()}>
                <Square className="size-3.5" aria-hidden />
                {t("export.cancel")}
              </button>
              <Loader2 className="spin size-4 text-accent" aria-hidden />
              <span className="text-[length:var(--text-xs)] text-fg-3">
                {t("sterile.noProgress")}
              </span>
            </>
          ) : (
            <button
              type="button"
              className="btn btn-primary"
              disabled={issues.length > 0}
              onClick={() => void startSterile()}
            >
              <Play className="size-3.5" aria-hidden />
              {t("sterile.start")}
            </button>
          )}
        </div>
      </Panel>

      {state.error !== null && (
        <Callout tone="danger">
          {describeCommandError(
            t,
            eventFailure({ error: state.error, error_code: state.errorCode }),
          )}
        </Callout>
      )}
      {result && (
        <Panel
          title={t("sterile.finished")}
          subtitle={<span className="num selectable">{result.destination}</span>}
          actions={
            <button type="button" className="btn btn-sm" onClick={() => reveal(result.destination)}>
              <FolderOpen className="size-3" aria-hidden />
              {t("result.openFolder")}
            </button>
          }
        >
          <StatRow>
            <Stat
              label={t("sterile.summary.total")}
              value={formatCount(result.summary.total_files, language)}
            />
            <Stat
              label={t("sterile.summary.strippedAndFormatted")}
              value={result.summary.stripped_and_formatted}
              tone="success"
            />
            <Stat
              label={t("sterile.summary.strippedOnly")}
              value={result.summary.stripped_only_no_formatter_found}
            />
            <Stat
              label={t("sterile.summary.unsupported")}
              value={result.summary.skipped_unsupported_language}
            />
            <Stat
              label={t("sterile.summary.sensitive")}
              value={result.summary.skipped_sensitive_or_redacted}
              tone={result.summary.skipped_sensitive_or_redacted > 0 ? "warning" : "neutral"}
            />
            <Stat
              label={t("sterile.summary.errors")}
              value={result.summary.errors}
              tone={result.summary.errors > 0 ? "danger" : "neutral"}
            />
          </StatRow>
          {result.archive && (
            <div className="flex flex-wrap items-center gap-2 text-[length:var(--text-sm)]">
              <Badge tone="success">{t("sterile.archive.ready")}</Badge>
              <span className="num selectable min-w-0 flex-1 truncate text-[length:var(--text-xs)]">
                {result.archive.path}
              </span>
              <span className="text-fg-3">
                {t("sterile.archive.files", { count: result.archive.file_count })} ·{" "}
                {formatBytes(result.archive.bytes, language)}
              </span>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => reveal(result.archive?.path ?? "")}
              >
                {t("result.openFolder")}
              </button>
            </div>
          )}
          <p className="eyebrow">{t("sterile.files.title")}</p>
          <ul className="max-h-72 divide-y divide-line overflow-auto rounded-[var(--radius-sm)] border border-line">
            {result.files.map((file) => {
              const detail = detailOf(t, file);
              return (
                <li
                  key={file.path}
                  className="flex items-center gap-2 px-3 py-1.5 text-[length:var(--text-xs)]"
                >
                  <span className="num selectable min-w-0 flex-1 truncate">{file.path}</span>
                  {detail && <span className="truncate text-fg-3">{detail}</span>}
                  <Badge tone={OUTCOME_TONE[file.outcome]}>
                    {t(`sterile.outcome.${file.outcome}`)}
                  </Badge>
                </li>
              );
            })}
          </ul>
        </Panel>
      )}
    </div>
  );
}
