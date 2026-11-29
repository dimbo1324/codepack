import type { ComparisonReport, HistoryReport } from "../types";
import { call } from "./core";

export const fetchHistory = (projectRoot: string | null, limit: number): Promise<HistoryReport> =>
  call("fetch_history", { projectRoot, limit });

export const compareExportRuns = (
  baseRunId: number,
  targetRunId: number,
): Promise<ComparisonReport> => call("compare_export_runs", { baseRunId, targetRunId });
