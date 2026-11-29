import { Check, Copy, Loader2, Play, Square } from "lucide-react";
import { useEffect, useRef, useState } from "react";

import { pickDirectory } from "@/api/client";
import type { ArchiveFormat } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { copyText } from "@/lib/clipboard";
import { cn } from "@/lib/cn";
import { archiveFormatOptions, archiveFormIssues, effectiveArchiveFormat } from "@/lib/exportForm";
import { formatCount, formatDuration, percent } from "@/lib/format";
import { PIPELINE_STEP_KEYS, stepState } from "@/lib/pipeline";
import { navigate } from "@/store/navigation";
import {
  cancelArchiveExport,
  setArchiveOutDir,
  startArchiveExport,
  useArchiveRun,
} from "@/store/pack/archiveRun";
import { updateConfig, useSession } from "@/store/pack/session";
import { useSingleFile } from "@/store/pack/singleFileRun";
import { pushToast } from "@/store/toasts";
import { PathField, Segmented, Switch } from "@/ui/controls";
import { Field, Panel, ProgressBar } from "@/ui/layout";

import { IssueList } from "./IssueList";

const CLOCK_TICK_MS = 500;

function useElapsed(startedAt: number | null, finishedAt: number | null, running: boolean) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!running) return;
    const handle = setInterval(() => setNow(Date.now()), CLOCK_TICK_MS);
    return () => clearInterval(handle);
  }, [running]);
  if (startedAt === null) return null;
  return formatDuration((running ? now : (finishedAt ?? now)) - startedAt);
}

export function ArchivePanel() {
  const t = useT();
  const config = useSession((state) => state.config);
  const hasProject = useSession((state) => state.project !== null);
  const saveDir = useSession((state) => state.saveDir);
  const rarTool = useSession((state) => state.capabilities?.rar_tool ?? null);
  const run = useArchiveRun();
  const singleRunning = useSingleFile((state) => state.running);
  const elapsed = useElapsed(run.startedAt, run.finishedAt, run.running);

  if (!config) return null;
  const format = effectiveArchiveFormat(config.archive_format, rarTool);
  const destination = run.outDir ?? saveDir;
  const issues = archiveFormIssues({
    hasProject,
    outDir: destination,
    format,
    rarTool,
    busy: run.running || singleRunning,
  });
  const options = archiveFormatOptions(rarTool).map((option) => ({
    value: option.value,
    label: t(option.labelKey),
    hint: t(option.hintKey, { tool: rarTool ?? "" }),
    disabled: option.disabled,
  }));

  const chooseOutDir = async () => {
    const chosen = await pickDirectory();
    if (chosen) setArchiveOutDir(chosen);
  };

  const progress = run.stepTotal > 0 ? percent(run.stepsDone, run.stepTotal) : 0;

  return (
    <Panel title={t("export.mode.archive")} subtitle={t("export.mode.archive.hint")}>
      <Field label={t("archive.format")}>
        <Segmented<ArchiveFormat>
          label={t("archive.format")}
          value={format}
          options={options}
          showHint
          disabled={run.running}
          onChange={(value) => updateConfig({ archive_format: value })}
        />
        {rarTool === null && (
          <p className="text-[length:var(--text-xs)] text-fg-3" data-testid="rar-hint">
            {t("archive.format.rar.unavailable")}
          </p>
        )}
      </Field>
      <PathField
        label={t("export.destination.folder")}
        path={destination}
        placeholder={t("export.destination.loading")}
        changeLabel={t("export.destination.change")}
        onChange={() => void chooseOutDir()}
        resetLabel={run.outDir ? t("export.destination.reset") : undefined}
        onReset={run.outDir ? () => setArchiveOutDir(null) : undefined}
        note={run.outDir ? undefined : t("export.destination.default")}
        disabled={run.running}
      />
      <IssueList issues={issues.filter((issue) => issue !== "export.issue.running")} />
      <div className="flex flex-wrap items-center gap-2">
        {run.running ? (
          <button
            type="button"
            className="btn btn-danger"
            disabled={run.cancelling}
            onClick={() => void cancelArchiveExport()}
          >
            <Square className="size-3.5" aria-hidden />
            {run.cancelling ? t("export.cancelling") : t("export.cancel")}
          </button>
        ) : (
          <button
            type="button"
            className="btn btn-primary"
            disabled={issues.length > 0}
            onClick={() => void startArchiveExport()}
          >
            <Play className="size-3.5" aria-hidden />
            {t("export.start")}
          </button>
        )}
        {run.result && !run.running && (
          <button type="button" className="btn" onClick={() => navigate("pack", "result")}>
            {t("export.viewResult")}
          </button>
        )}
        {elapsed && (
          <span className="num ml-auto text-[length:var(--text-xs)] text-fg-3">
            {t("export.elapsed")} {elapsed}
          </span>
        )}
      </div>
      {(run.running || run.startedAt !== null) && (
        <div className="flex flex-col gap-2">
          <div className="flex items-center justify-between text-[length:var(--text-xs)] text-fg-2">
            <span>
              {t("export.progress", {
                current: Math.min(run.stepsDone + (run.running ? 1 : 0), run.stepTotal),
                total: run.stepTotal,
              })}
            </span>
            {run.running && <Loader2 className="spin size-3.5 text-accent" aria-hidden />}
          </div>
          <ProgressBar value={progress} label={t("export.running")} />
          <ol className="grid grid-cols-4 gap-1.5 sm:grid-cols-8">
            {Array.from({ length: run.stepTotal }, (_, index) => {
              const state = stepState(index + 1, run.stepsDone, run.stepCurrent);
              const key = PIPELINE_STEP_KEYS[index];
              return (
                <li
                  key={key ?? index}
                  data-state={state}
                  className={cn(
                    "flex items-center gap-1 truncate rounded-[var(--radius-xs)] border px-1.5 py-1 text-[length:var(--text-2xs)]",
                    state === "done" && "border-accent-line text-fg",
                    state === "running" && "border-accent bg-accent-soft text-fg",
                    state === "pending" && "border-line text-fg-3",
                  )}
                >
                  {state === "done" && (
                    <Check className="size-3 shrink-0 text-accent" aria-hidden />
                  )}
                  <span className="truncate">
                    {key ? t(key) : t("pipeline.step.generic", { n: index + 1 })}
                  </span>
                </li>
              );
            })}
          </ol>
          <ExportLog />
        </div>
      )}
    </Panel>
  );
}

function ExportLog() {
  const t = useT();
  const language = useLanguage();
  const log = useArchiveRun((state) => state.log);
  const dropped = useArchiveRun((state) => state.logDropped);
  const [follow, setFollow] = useState(true);
  const ref = useRef<HTMLPreElement | null>(null);

  useEffect(() => {
    if (follow && ref.current) ref.current.scrollTop = ref.current.scrollHeight;
  }, [log, follow]);

  const copy = async () => {
    const copied = await copyText(log.join("\n"));
    pushToast(copied ? "success" : "danger", copied ? "log.copied" : "log.copyFailed");
  };

  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center gap-3">
        <span className="eyebrow">{t("log.title")}</span>
        <span className="num text-[length:var(--text-2xs)] text-fg-3">
          {t("log.lines", { count: formatCount(log.length, language) })}
        </span>
        {dropped > 0 && (
          <span className="text-[length:var(--text-2xs)] text-warning">
            {t("log.dropped", { count: dropped })}
          </span>
        )}
        <div className="ml-auto flex items-center gap-3">
          <Switch label={t("log.follow")} checked={follow} onChange={setFollow} />
          <button
            type="button"
            className="btn btn-sm"
            disabled={log.length === 0}
            onClick={() => void copy()}
          >
            <Copy className="size-3" aria-hidden />
            {t("log.copy")}
          </button>
        </div>
      </div>
      <pre
        ref={ref}
        className="num selectable h-40 overflow-auto rounded-[var(--radius-sm)] border border-line bg-surface-2 p-2 text-[length:var(--text-2xs)] leading-relaxed text-fg-2"
      >
        {log.length === 0 ? t("log.empty") : log.join("\n")}
      </pre>
    </div>
  );
}
