import { ArrowRight, Eye, HelpCircle, Loader2, RefreshCw } from "lucide-react";
import { useMemo, useState } from "react";

import { explainFile } from "@/api/client";
import type { FileExplanation, FileStatus } from "@/api/types";
import { verdictLabel } from "@/i18n/enums";
import { useLanguage, useT } from "@/i18n/useT";
import { reasonLabel } from "@/lib/reasons";
import { formatBytes, formatCompact, formatCount } from "@/lib/format";
import { countFiles, directoryPaths, filterTree, flattenTree, isFilterActive } from "@/lib/tree";
import { navigate } from "@/store/navigation";
import {
  clearOverrides,
  isPreviewStale,
  runPreview,
  setOverride,
  useSession,
} from "@/store/pack/session";
import { reportError } from "@/store/toasts";
import { SearchInput, Segmented } from "@/ui/controls";
import { HelpHint } from "@/ui/HelpHint";
import { Callout, EmptyState, Panel, Stat, StatRow } from "@/ui/layout";

import { RequireProject, SlideActions } from "./Gate";
import { PreviewTree } from "./PreviewTree";

export function PreviewSlide() {
  return (
    <RequireProject>
      <PreviewBody />
    </RequireProject>
  );
}

function PreviewBody() {
  const t = useT();
  const language = useLanguage();
  const preview = useSession((state) => state.preview);
  const loading = useSession((state) => state.previewLoading);
  const overrides = useSession((state) => state.overrides);
  const stale = useSession(isPreviewStale);
  const [query, setQuery] = useState("");
  const [status, setStatus] = useState<FileStatus | "all">("all");
  const [expanded, setExpanded] = useState<ReadonlySet<string>>(() => new Set());

  const filter = useMemo(() => ({ query, status }), [query, status]);
  const filtering = isFilterActive(filter);
  const visible = useMemo(
    () => (preview ? filterTree(preview.tree, filter) : null),
    [preview, filter],
  );
  const rows = useMemo(
    () => (visible ? flattenTree(visible, expanded, filtering) : []),
    [visible, expanded, filtering],
  );
  const overrideCount = Object.keys(overrides).length;

  const toggle = (path: string) =>
    setExpanded((current) => {
      const next = new Set(current);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });

  return (
    <div className="flex flex-col gap-4">
      <SlideActions>
        <button type="button" className="btn" disabled={loading} onClick={() => void runPreview()}>
          {loading ? (
            <Loader2 className="spin size-3.5" aria-hidden />
          ) : (
            <RefreshCw className="size-3.5" aria-hidden />
          )}
          {loading ? t("preview.loading") : preview ? t("preview.refresh") : t("preview.run")}
        </button>
        <button
          type="button"
          className="btn btn-primary"
          onClick={() => navigate("pack", "export")}
        >
          {t("preview.continue")}
          <ArrowRight className="size-3.5" aria-hidden />
        </button>
      </SlideActions>

      {stale && <Callout tone="warning">{t("preview.stale")}</Callout>}

      {!preview ? (
        <Panel>
          <EmptyState icon={Eye} title={t("preview.none")} />
        </Panel>
      ) : (
        <>
          <StatRow>
            <Stat
              label={t("preview.stat.included")}
              value={formatCount(preview.included_files, language)}
              tone="success"
            />
            <Stat
              label={t("preview.stat.excluded")}
              value={formatCount(preview.excluded_files, language)}
            />
            <Stat
              label={t("preview.stat.size")}
              value={formatBytes(preview.estimated_bytes, language)}
              help="pack.estimates"
            />
            <Stat
              label={t("preview.stat.tokens")}
              value={formatCompact(preview.estimated_tokens, language)}
            />
            <Stat
              label={t("preview.stat.skippedDirs")}
              value={formatCount(preview.skipped_dirs, language)}
            />
          </StatRow>
          {preview.dropped_by_budget > 0 && (
            <Callout tone="warning">
              {t("preview.budgetDropped", { count: preview.dropped_by_budget })}
            </Callout>
          )}
          {preview.sensitive_count > 0 && (
            <Callout tone="accent">
              {t("preview.sensitive", { count: preview.sensitive_count })}
            </Callout>
          )}
          <Panel
            actions={
              overrideCount > 0 && (
                <>
                  <span className="text-[length:var(--text-xs)] text-fg-2">
                    {t("preview.overrides.count", { count: overrideCount })}
                  </span>
                  <button type="button" className="btn btn-sm" onClick={clearOverrides}>
                    {t("preview.overrides.clear")}
                  </button>
                </>
              )
            }
            title={undefined}
          >
            <div className="flex flex-wrap items-center gap-2">
              <SearchInput
                value={query}
                onChange={setQuery}
                placeholder={t("preview.search")}
                clearLabel={t("common.clear")}
              />
              <Segmented<FileStatus | "all">
                label={t("preview.filter.all")}
                size="sm"
                value={status}
                onChange={setStatus}
                options={[
                  { value: "all", label: t("preview.filter.all") },
                  { value: "included", label: t("preview.filter.included") },
                  { value: "excluded", label: t("preview.filter.excluded") },
                  { value: "warning", label: t("preview.filter.warning") },
                ]}
              />
              <button
                type="button"
                className="btn btn-sm btn-ghost"
                disabled={filtering}
                onClick={() => setExpanded(new Set(directoryPaths(preview.tree)))}
              >
                {t("preview.expandAll")}
              </button>
              <button
                type="button"
                className="btn btn-sm btn-ghost"
                disabled={filtering}
                onClick={() => setExpanded(new Set())}
              >
                {t("preview.collapseAll")}
              </button>
              <HelpHint topic="pack.overrides" about={t("preview.overrides.clear")} />
            </div>
            {filtering && (
              <p className="text-[length:var(--text-xs)] text-fg-3" data-testid="preview-matches">
                {visible
                  ? t("preview.matches", { count: countFiles(visible) })
                  : t("preview.noMatches")}
              </p>
            )}
            {rows.length > 0 && (
              <PreviewTree
                rows={rows}
                overrides={overrides}
                forceOpen={filtering}
                onToggle={toggle}
                onOverride={setOverride}
              />
            )}
          </Panel>
        </>
      )}
      <ExplainPanel />
    </div>
  );
}

function ExplainPanel() {
  const t = useT();
  const language = useLanguage();
  const [path, setPath] = useState("");
  const [asking, setAsking] = useState(false);
  const [answer, setAnswer] = useState<FileExplanation | null>(null);

  const ask = async () => {
    const { project, config } = useSession.getState();
    const file = path.trim();
    if (!file || !project || !config) return;
    setAsking(true);
    try {
      setAnswer(await explainFile(project.root, config, file));
    } catch (error) {
      setAnswer(null);
      reportError("preview.explain.failed", error);
    } finally {
      setAsking(false);
    }
  };

  return (
    <Panel title={t("preview.explain.title")} help="pack.explain">
      <form
        className="flex gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          void ask();
        }}
      >
        <input
          className="input num"
          value={path}
          onChange={(event) => setPath(event.target.value)}
          placeholder={t("preview.explain.placeholder")}
          aria-label={t("preview.explain.placeholder")}
        />
        <button type="submit" className="btn" disabled={asking || path.trim() === ""}>
          <HelpCircle className="size-3.5" aria-hidden />
          {asking ? t("preview.explain.asking") : t("preview.explain.ask")}
        </button>
      </form>
      {answer && (
        <dl className="grid grid-cols-[max-content_1fr] gap-x-6 gap-y-1 text-[length:var(--text-sm)]">
          <dt className="text-fg-3">{t("preview.explain.verdict")}</dt>
          <dd className="num">{verdictLabel(t, answer.verdict)}</dd>
          <dt className="text-fg-3">{t("preview.explain.reason")}</dt>
          <dd className="selectable">{reasonLabel(t, answer.reason)}</dd>
          {answer.size !== null && (
            <>
              <dt className="text-fg-3">{t("preview.stat.size")}</dt>
              <dd className="num">{formatBytes(answer.size, language)}</dd>
            </>
          )}
          {answer.skipped_directory && (
            <>
              <dt className="text-fg-3">{t("preview.explain.skipped")}</dt>
              <dd className="num">{answer.skipped_directory}</dd>
            </>
          )}
          {!answer.exists_on_disk && (
            <>
              <dt className="text-fg-3" />
              <dd className="text-warning">{t("preview.explain.missing")}</dd>
            </>
          )}
        </dl>
      )}
    </Panel>
  );
}
