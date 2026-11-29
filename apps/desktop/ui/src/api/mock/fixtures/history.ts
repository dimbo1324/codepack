import type { ComparisonReport, HistoryEntry } from "../../types";
import { MOCK_DESKTOP, MOCK_HOME, MOCK_PROJECT } from "./app";

const SECONDS_PER_HOUR = 3600;
const HOURS_BETWEEN_RUNS = 5;
const NEWEST_RUN_ID = 40;

export const OTHER_PROJECT = `${MOCK_HOME}\\projects\\api-gateway`;

/** Newest first: one good run, a cancelled one, a failed one, then another good one. */
export function historyRuns(nowUnix: number): HistoryEntry[] {
  return [0, 1, 2, 3].map((index) => {
    const successful = index !== 2;
    const cancelled = index === 1;
    return run(nowUnix, index, MOCK_PROJECT, "orbit-shop", successful, cancelled);
  });
}

export function otherProjectRun(nowUnix: number): HistoryEntry {
  return run(nowUnix, 4, OTHER_PROJECT, "api-gateway", true, false);
}

function run(
  nowUnix: number,
  index: number,
  root: string,
  name: string,
  successful: boolean,
  cancelled: boolean,
): HistoryEntry {
  const started = nowUnix - (index + 1) * SECONDS_PER_HOUR * HOURS_BETWEEN_RUNS;
  const id = NEWEST_RUN_ID - index;
  return {
    id,
    project_name: name,
    project_root: root,
    started_at: started,
    started_at_utc: new Date(started * 1000).toISOString().replace("T", " ").slice(0, 19) + " UTC",
    successful,
    cancelled,
    produced_snapshot: successful && !cancelled,
    profile: "ai_full",
    safe_mode: "balanced",
    diff_mode: "all",
    files_copied: 14 - index,
    bytes_total: 98_000 - index * 3_000,
    tokens_est: 24_500,
    redacted_count: 2,
    result_path: `${MOCK_DESKTOP}\\${name}_export_${id}`,
  };
}

export const COMPARISON: ComparisonReport = {
  added: [
    { path: "src/cart/coupons.ts", size_bytes: 2_144 },
    { path: "src/cart/coupons.test.ts", size_bytes: 1_380 },
  ],
  removed: [{ path: "src/legacy/discount.ts", size_bytes: 980 }],
  modified: [
    { path: "src/api/client.ts", old_size_bytes: 8_904, new_size_bytes: 9_420 },
    { path: "package.json", old_size_bytes: 1_640, new_size_bytes: 1_702 },
  ],
  unchanged_count: 11,
};
