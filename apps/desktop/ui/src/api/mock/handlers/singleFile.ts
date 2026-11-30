import type {
  SingleFileFinishedEvent,
  SingleFileFormat,
  SingleFileOptions,
  SingleFilePlan,
} from "../../types";
import { baseName, type MockContext, type MockHandlers } from "../context";
import { FILES } from "../fixtures";

const TOKENS_PER_BYTE = 0.25;
const BINARY_FILES = 2;
const PROGRESS_STEPS = 20;
/** The mock's clipboard ceiling; the real one is the backend's. */
export const MOCK_CLIPBOARD_LIMIT_BYTES = 4 * 1024 * 1024;
const CHANGED_UNCOMMITTED = ["src\\cart\\Cart.tsx", "src\\cart\\cartMath.ts"];
const CHANGED_SINCE_EXPORT = [...CHANGED_UNCOMMITTED, "src\\api\\client.ts", "package.json"];

export function mockSingleFilePlan(options: SingleFileOptions): SingleFilePlan {
  let excluded = 0;
  const files = FILES.filter((file) => {
    if (file.reason === "Binary file") return false;
    const forced = options.file_overrides[file.path];
    if (forced !== undefined) {
      if (!forced) excluded += 1;
      return forced;
    }
    const sensitive = file.status === "warning";
    const allowed = file.status === "included" || (sensitive && options.safety_mode === "full");
    const changed =
      options.scope === "all" ||
      (options.scope === "uncommitted" ? CHANGED_UNCOMMITTED : CHANGED_SINCE_EXPORT).includes(
        file.path,
      );
    if (!allowed || !changed) excluded += 1;
    return allowed && changed;
  }).map((file) => ({
    relative_path: file.path,
    size_bytes: file.size,
    tokens: Math.round(file.size * TOKENS_PER_BYTE),
  }));

  const totalBytes = files.reduce((sum, file) => sum + file.size_bytes, 0);
  const tokens = files.reduce((sum, file) => sum + file.tokens, 0);
  const limit = options.split_max_tokens;
  const oversized = limit === null ? [] : files.filter((file) => file.tokens > limit);
  const warnings = oversized.map(
    (file) => `${file.relative_path} alone exceeds the part limit and gets a part of its own.`,
  );
  if (options.safety_mode === "full") {
    warnings.push("Full safety mode: secrets are written as they are.");
  }
  return {
    files,
    total_bytes: totalBytes,
    estimated_tokens: tokens,
    parts: limit === null ? 1 : Math.max(1, Math.ceil(tokens / limit)),
    skipped_binary: BINARY_FILES,
    skipped_too_large: 0,
    skipped_unreadable: 0,
    excluded_by_plan: excluded,
    warnings,
  };
}

function partPaths(outputPath: string, parts: number): string[] {
  if (parts <= 1) return [outputPath];
  const name = baseName(outputPath);
  const dot = name.lastIndexOf(".");
  const stem = outputPath.slice(0, outputPath.length - (name.length - dot));
  const extension = name.slice(dot);
  return Array.from({ length: parts }, (_, index) => `${stem}.part${index + 1}${extension}`);
}

export function singleFileHandlers({ emit, tickMs }: MockContext): MockHandlers {
  let sequence = 0;
  const cancelled = new Set<string>();

  const start = (outputPath: string, options: SingleFileOptions): string => {
    const runId = `onefile-${++sequence}`;
    const plan = mockSingleFilePlan(options);
    let done = 0;
    const finish = (wasCancelled: boolean) => {
      const paths = wasCancelled ? [] : partPaths(outputPath, plan.parts);
      const event: SingleFileFinishedEvent = {
        run_id: runId,
        ok: !wasCancelled,
        cancelled: wasCancelled,
        error: null,
        output_path: paths[0] ?? null,
        output_paths: paths,
        files_written: wasCancelled ? 0 : plan.files.length,
        skipped_binary: plan.skipped_binary,
        skipped_too_large: plan.skipped_too_large,
        skipped_unreadable: plan.skipped_unreadable,
        excluded_by_plan: plan.excluded_by_plan,
        redacted_substitutions: options.safety_mode === "full" ? 0 : 2,
        output_bytes: wasCancelled ? 0 : plan.total_bytes,
        estimated_tokens: wasCancelled ? 0 : plan.estimated_tokens,
      };
      emit("onefile:finished", event);
    };
    const tick = () => {
      if (cancelled.has(runId)) return finish(true);
      if (done >= PROGRESS_STEPS) return finish(false);
      done += 1;
      emit("onefile:progress", { run_id: runId, done, total: PROGRESS_STEPS });
      setTimeout(tick, tickMs);
    };
    setTimeout(tick, tickMs);
    return runId;
  };

  return {
    default_single_file_name: ({ projectRoot, format }) =>
      `${baseName(projectRoot as string)}_source.${format as SingleFileFormat}`,
    plan_single_file: ({ options }) => mockSingleFilePlan(options as SingleFileOptions),
    start_single_file_export: ({ outputPath, options }) =>
      start(outputPath as string, options as SingleFileOptions),
    cancel_single_file_export: ({ runId }) => {
      cancelled.add(runId as string);
    },
    copy_single_file: ({ options }) => {
      const plan = mockSingleFilePlan(options as SingleFileOptions);
      if (plan.total_bytes > MOCK_CLIPBOARD_LIMIT_BYTES) {
        throw {
          code: "single_file_too_large",
          message: "The result is too large for the clipboard; write it to a file.",
        };
      }
      const text = plan.files.map((file) => `## ${file.relative_path}\n\n…\n`).join("\n");
      return { text, bytes: text.length, estimated_tokens: plan.estimated_tokens };
    },
  };
}
