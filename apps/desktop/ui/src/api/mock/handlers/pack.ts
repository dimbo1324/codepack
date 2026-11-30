import type { MockContext, MockHandlers } from "../context";
import {
  buildTree,
  COMPARISON,
  countTree,
  FINDINGS,
  historyRuns,
  MOCK_DESKTOP,
  MOCK_PROJECT,
  otherProjectRun,
  PROFILE_SUMMARY,
} from "../fixtures";
import { createRunSimulator } from "../runs";

const TOKENS_PER_BYTE = 0.25;

export function packHandlers({ emit, tickMs, settings, rarTool }: MockContext): MockHandlers {
  const runs = createRunSimulator(emit, tickMs);

  return {
    preview_project: ({ fileOverrides }) => {
      const tree = buildTree(fileOverrides as Record<string, boolean>);
      const counts = countTree(tree);
      return {
        project: MOCK_PROJECT,
        profile: settings.current.export_profile,
        safe_mode: settings.current.safe_export_mode,
        diff_mode: settings.current.diff_export_mode,
        included_files: counts.included,
        excluded_files: counts.excluded,
        skipped_dirs: 3,
        estimated_bytes: counts.bytes,
        estimated_bytes_human: `${(counts.bytes / 1024).toFixed(2)} KB`,
        estimated_tokens: Math.round(counts.bytes * TOKENS_PER_BYTE),
        dropped_by_budget: 0,
        sensitive_count: 3,
        tree,
      };
    },
    scan_project: () => ({
      project: MOCK_PROJECT,
      safe_mode: settings.current.safe_export_mode,
      scanned_files: 20,
      summary: {
        sensitive_files: 2,
        potential_secrets: 1,
        risky_code: 1,
        total_findings: FINDINGS.length,
        critical: 2,
      },
      findings: FINDINGS,
    }),
    explain_file: ({ file }) => ({
      file: file as string,
      profile: settings.current.export_profile,
      safe_mode: settings.current.safe_export_mode,
      diff_mode: "all",
      verdict: String(file).includes(".env") ? "excluded" : "included",
      reason: String(file).includes(".env")
        ? "Excluded by the safety mode: sensitive file name"
        : "Matched by the export profile",
      group: "source",
      severity: null,
      size: 1_204,
      size_human: "1.18 KB",
      skipped_directory: null,
      exists_on_disk: true,
    }),
    default_save_dir: () => MOCK_DESKTOP,
    archive_capabilities: () => ({ rar_tool: rarTool }),
    start_export: ({ outDir }) => runs.startExport(outDir as string),
    cancel_export: ({ runId }) => runs.cancel(runId as string),
    start_sanitize: (args) => runs.startSanitize(args),
    cancel_sanitize: ({ runId }) => runs.cancel(runId as string),
    ai_api_ask: () => runs.startAsk(),
    fetch_history: ({ projectRoot }) => {
      const now = Math.floor(Date.now() / 1000);
      const root = (projectRoot as string | null) ?? null;
      return {
        project: root,
        runs: root === null ? [...historyRuns(now), otherProjectRun(now)] : historyRuns(now),
      };
    },
    compare_export_runs: ({ baseRunId, targetRunId }) => {
      if (baseRunId === targetRunId)
        throw { code: "runs_different_projects", message: "Choose two different runs." };
      return COMPARISON;
    },
    read_project_profile: () => PROFILE_SUMMARY,
    open_dashboard: () => undefined,
    open_project_overview: () => undefined,
    open_onboarding_guide: () => undefined,
    open_review_checklist: () => undefined,
    start_watch: () => undefined,
    stop_watch: () => undefined,
  };
}
