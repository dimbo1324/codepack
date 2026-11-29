import type { ExportReport, SafetyMode, SanitizeReport, SingleFileFinishedEvent } from "../types";
import { MOCK_PROJECT } from "./fixtures";

type Emit = (event: string, payload: unknown) => void;

const PIPELINE = [
  "plan",
  "copy",
  "structure",
  "git",
  "text dump",
  "analytics",
  "manifest",
  "archive",
];
const SINGLE_FILE_TOTAL = 20;
const BYTES_PER_FILE = 4_096;
const SANITIZE_DELAY_TICKS = 6;
const ASK_DELAY_TICKS = 8;

export function createRunSimulator(emit: Emit, tickMs: number) {
  let sequence = 0;
  const cancelled = new Set<string>();
  const nextId = (prefix: string) => `${prefix}-${++sequence}`;

  const later = (ticks: number, action: () => void) => {
    setTimeout(action, ticks * tickMs);
  };

  function startExport(outDir: string): string {
    const runId = nextId("export");
    const total = PIPELINE.length;
    let step = 0;
    const finish = (wasCancelled: boolean) => {
      const report: ExportReport = {
        run_id: sequence,
        project: MOCK_PROJECT,
        profile: "ai_full",
        safe_mode: "balanced",
        diff_mode: "all",
        successful: !wasCancelled,
        cancelled: wasCancelled,
        files_copied: wasCancelled ? 6 : 14,
        files_skipped: 6,
        errors: 0,
        result_path: `${outDir}\\orbit-shop_export_${sequence}`,
        archives: [`${outDir}\\orbit-shop_export_${sequence}.zip`],
        staging_dir: `${outDir}\\.staging`,
        critical_findings: 2,
      };
      emit("export:finished", { run_id: runId, report, error: null });
    };
    const tick = () => {
      if (cancelled.has(runId)) return finish(true);
      if (step >= total) return finish(false);
      const label = `${step + 1}/${total}: ${PIPELINE[step]}`;
      emit("export:progress", {
        run_id: runId,
        message: `Started ${label}`,
        step: label,
        step_finished: false,
      });
      emit("export:progress", {
        run_id: runId,
        message: `Finished ${label}`,
        step: label,
        step_finished: true,
      });
      step += 1;
      later(1, tick);
    };
    later(1, tick);
    return runId;
  }

  function startSingleFile(outputPath: string, safetyMode: SafetyMode): string {
    const runId = nextId("onefile");
    let done = 0;
    const finish = (wasCancelled: boolean) => {
      const event: SingleFileFinishedEvent = {
        run_id: runId,
        ok: !wasCancelled,
        cancelled: wasCancelled,
        error: null,
        output_path: wasCancelled ? null : outputPath,
        files_written: done,
        skipped_binary: 2,
        skipped_too_large: 1,
        skipped_unreadable: 0,
        excluded_by_plan: safetyMode === "full" ? 0 : 3,
        redacted_substitutions: safetyMode === "full" ? 0 : 2,
        output_bytes: done * BYTES_PER_FILE,
      };
      emit("onefile:finished", event);
    };
    const tick = () => {
      if (cancelled.has(runId)) return finish(true);
      if (done >= SINGLE_FILE_TOTAL) return finish(false);
      done += 1;
      emit("onefile:progress", { run_id: runId, done, total: SINGLE_FILE_TOTAL });
      later(1, tick);
    };
    later(1, tick);
    return runId;
  }

  function startSanitize(args: Record<string, unknown>): string {
    const runId = nextId("sanitize");
    later(SANITIZE_DELAY_TICKS, () => {
      if (cancelled.has(runId)) {
        emit("sanitize:finished", { run_id: runId, report: null, error: "Cancelled" });
        return;
      }
      const archivePath = args.archivePath as string | null;
      const report: SanitizeReport = {
        source: args.sourceRoot as string,
        destination: args.destinationRoot as string,
        safety_mode: args.safetyMode as string,
        archive: archivePath
          ? { path: archivePath, format: String(args.archiveFormat), file_count: 12, bytes: 54_321 }
          : null,
        summary: {
          total_files: 14,
          stripped_and_formatted: 9,
          stripped_only_no_formatter_found: 2,
          skipped_unsupported_language: 2,
          skipped_sensitive_or_redacted: 1,
          errors: 0,
        },
        files: [
          {
            path: "src\\main.ts",
            outcome: "stripped_and_formatted",
            detail_kind: "formatted_by",
            detail: "prettier",
          },
          {
            path: "server\\main.go",
            outcome: "stripped_and_formatted",
            detail_kind: "formatted_by",
            detail: "gofmt",
          },
          {
            path: "server\\db\\migrations.sql",
            outcome: "stripped_only_no_formatter_found",
            detail_kind: "no_formatter",
            detail: "SQL",
          },
          {
            path: "public\\logo.png",
            outcome: "skipped_unsupported_language",
            detail_kind: "unsupported_language",
            detail: null,
          },
          {
            path: ".env",
            outcome: "skipped_sensitive_or_redacted",
            detail_kind: "sensitive",
            detail: null,
          },
        ],
      };
      emit("sanitize:finished", { run_id: runId, report, error: null });
    });
    return runId;
  }

  function startAsk(): string {
    const runId = nextId("ask");
    later(ASK_DELAY_TICKS, () =>
      emit("ai:finished", {
        run_id: runId,
        answer: {
          text: "The riskiest area is the TLS configuration in server/main.go.",
          model: "model-large",
          input_tokens: 20_480,
          output_tokens: 320,
          stopped_early: null,
          answer_file: "AI_ANSWERS.md",
        },
        error: null,
      }),
    );
    return runId;
  }

  return {
    startExport,
    startSingleFile,
    startSanitize,
    startAsk,
    cancel: (runId: string) => {
      cancelled.add(runId);
    },
  };
}
