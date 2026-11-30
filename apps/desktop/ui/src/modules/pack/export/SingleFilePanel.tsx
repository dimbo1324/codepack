import { ClipboardCopy, ListChecks, Loader2, Play, Square } from "lucide-react";
import { useEffect } from "react";

import { useT } from "@/i18n/useT";
import { singleFileFormIssues } from "@/lib/exportForm";
import { percent } from "@/lib/format";
import { useArchiveRun } from "@/store/pack/archiveRun";
import { useSession } from "@/store/pack/session";
import {
  buildSingleFilePlan,
  copySingleFileToClipboard,
  currentPlanStamp,
  retryClipboard,
  useSingleFilePlan,
} from "@/store/pack/singleFilePlan";
import {
  cancelSingleFile,
  chooseSingleFileTarget,
  refreshSingleFileTarget,
  resetSingleFileTarget,
  startSingleFile,
  useSingleFile,
} from "@/store/pack/singleFileRun";
import { PathField } from "@/ui/controls";
import { HelpHint } from "@/ui/HelpHint";
import { Panel, ProgressBar } from "@/ui/layout";

import { IssueList } from "./IssueList";
import { SingleFileOptionsFields } from "./SingleFileOptionsFields";
import { SingleFilePlanView } from "./SingleFilePlanView";
import { SingleFileResultView } from "./SingleFileResult";

export function SingleFilePanel() {
  const t = useT();
  const projectRoot = useSession((state) => state.project?.root ?? null);
  const saveDir = useSession((state) => state.saveDir);
  const archiveRunning = useArchiveRun((state) => state.running);
  const state = useSingleFile();
  const planning = useSingleFilePlan((plan) => plan.loading);
  const copying = useSingleFilePlan((plan) => plan.copying);
  const uncopied = useSingleFilePlan((plan) => plan.uncopied);

  const hasTarget = state.target !== null;

  useEffect(() => {
    if (projectRoot && saveDir) void refreshSingleFileTarget();
  }, [projectRoot, saveDir, state.folder, hasTarget]);

  const issues = singleFileFormIssues({
    hasProject: projectRoot !== null,
    outputPath: state.target?.path ?? null,
    busy: state.running || archiveRunning,
  });
  const chosen = state.target?.custom === true || state.folder !== null;
  const retryable = uncopied !== null && uncopied.stamp === currentPlanStamp(state);

  return (
    <Panel title={t("export.mode.single")}>
      <SingleFileOptionsFields />
      <PathField
        label={t("export.destination.file")}
        help="pack.destination"
        path={state.target?.path ?? null}
        placeholder={t("export.destination.loading")}
        changeLabel={t("export.destination.change")}
        onChange={() => void chooseSingleFileTarget()}
        resetLabel={chosen ? t("export.destination.reset") : undefined}
        onReset={chosen ? () => void resetSingleFileTarget() : undefined}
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
        <button
          type="button"
          className="btn"
          disabled={projectRoot === null || planning || state.running}
          onClick={() => void buildSingleFilePlan()}
        >
          {planning ? (
            <Loader2 className="spin size-3.5" aria-hidden />
          ) : (
            <ListChecks className="size-3.5" aria-hidden />
          )}
          {planning ? t("onefile.plan.building") : t("onefile.plan.build")}
        </button>
        <HelpHint topic="single.plan" about={t("onefile.plan.build")} />
        <button
          type="button"
          className="btn"
          disabled={projectRoot === null || copying || state.running}
          onClick={() => void copySingleFileToClipboard()}
        >
          {copying ? (
            <Loader2 className="spin size-3.5" aria-hidden />
          ) : (
            <ClipboardCopy className="size-3.5" aria-hidden />
          )}
          {copying ? t("onefile.copy.working") : t("onefile.copy")}
        </button>
        <HelpHint topic="single.clipboard" about={t("onefile.copy")} />
        {retryable && (
          <button type="button" className="btn" onClick={() => void retryClipboard()}>
            {t("onefile.copy.retry")}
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
      {state.result && !state.running && <SingleFileResultView result={state.result} />}
      <SingleFilePlanView />
    </Panel>
  );
}
