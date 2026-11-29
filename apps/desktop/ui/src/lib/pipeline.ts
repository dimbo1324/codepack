// The export pipeline's steps. The ordinal is parsed out of the engine's `"3/8: git"`
// label rather than matched by name, so a renamed step still lands in its slot.
import type { TranslationKey } from "@/i18n/translate";

export const PIPELINE_STEP_KEYS: TranslationKey[] = [
  "pipeline.step.plan",
  "pipeline.step.copy",
  "pipeline.step.structure",
  "pipeline.step.git",
  "pipeline.step.textDump",
  "pipeline.step.analytics",
  "pipeline.step.manifest",
  "pipeline.step.archive",
];

export const PIPELINE_STEP_COUNT = PIPELINE_STEP_KEYS.length;

export interface ParsedStep {
  ordinal: number;
  total: number;
}

const STEP_PATTERN = /^\s*(\d+)\s*\/\s*(\d+)/;

export function parseStep(label: string | null): ParsedStep | null {
  if (!label) return null;
  const match = STEP_PATTERN.exec(label);
  if (!match) return null;
  const ordinal = Number(match[1]);
  const total = Number(match[2]);
  if (!Number.isFinite(ordinal) || !Number.isFinite(total) || ordinal < 1) return null;
  return { ordinal, total };
}

export type StepState = "done" | "running" | "pending";

export function stepState(ordinal: number, completed: number, current: number | null): StepState {
  if (ordinal <= completed) return "done";
  if (current !== null && ordinal === current) return "running";
  return "pending";
}
