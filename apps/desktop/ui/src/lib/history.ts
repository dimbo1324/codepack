// Which two recorded runs may be compared, and how the answer is laid out.
import type { ComparisonReport, HistoryEntry } from "@/api/types";
import type { TranslationKey } from "@/i18n/translate";

export const COMPARED_RUNS = 2;

/** Why this run cannot join the selection, or `null` when it can. A selected run can
 * always be unticked. */
export function comparisonBlock(
  entry: HistoryEntry,
  selected: readonly HistoryEntry[],
): TranslationKey | null {
  if (selected.some((other) => other.id === entry.id)) return null;
  if (!entry.produced_snapshot) return "history.compare.noSnapshot";
  const first = selected[0];
  if (first && first.project_root !== entry.project_root) return "history.compare.otherProject";
  if (selected.length >= COMPARED_RUNS) return "history.compare.twoAlready";
  return null;
}

/** The older run is the base and the newer the target, whichever was ticked first. */
export function comparisonPair(
  selected: readonly HistoryEntry[],
): { base: HistoryEntry; target: HistoryEntry } | null {
  if (selected.length !== COMPARED_RUNS) return null;
  const [base, target] = [...selected].sort((a, b) => a.started_at - b.started_at || a.id - b.id);
  return base && target ? { base, target } : null;
}

export type ChangeKind = "added" | "removed" | "modified";

export interface ChangeRow {
  kind: ChangeKind;
  path: string;
  oldBytes: number | null;
  newBytes: number | null;
}

export function changeRows(report: ComparisonReport): ChangeRow[] {
  return [
    ...report.added.map((file): ChangeRow => ({
      kind: "added",
      path: file.path,
      oldBytes: null,
      newBytes: file.size_bytes,
    })),
    ...report.removed.map((file): ChangeRow => ({
      kind: "removed",
      path: file.path,
      oldBytes: file.size_bytes,
      newBytes: null,
    })),
    ...report.modified.map((file): ChangeRow => ({
      kind: "modified",
      path: file.path,
      oldBytes: file.old_size_bytes,
      newBytes: file.new_size_bytes,
    })),
  ];
}
