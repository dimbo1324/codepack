// Backend enum values arrive as bare identifiers. Each lookup falls back to the
// identifier itself: a value this table has not heard of is still shown as the backend
// said it, never relabelled or hidden.
import type { Translate, TranslationKey } from "./translate";

type Table = Record<string, TranslationKey>;

const SEVERITY: Table = {
  critical: "severity.critical",
  high: "severity.high",
  medium: "severity.medium",
  low: "severity.low",
  warning: "severity.warning",
};

const CONFIDENCE: Table = {
  high: "confidence.high",
  medium: "confidence.medium",
  low: "confidence.low",
};

const SAFE_MODE: Table = {
  safe: "security.safeMode.safe",
  balanced: "security.safeMode.balanced",
  full: "security.safeMode.full",
};

const DIFF_MODE: Table = {
  all: "settings.diffMode.all",
  last_export: "settings.diffMode.lastExport",
  git_ref: "settings.diffMode.gitRef",
  uncommitted: "settings.diffMode.uncommitted",
};

const RISK: Table = {
  low: "risk.low",
  medium: "risk.medium",
  high: "risk.high",
  critical: "risk.critical",
};

function lookup(table: Table, t: Translate, value: string): string {
  const key = table[value];
  return key ? t(key) : value;
}

export const severityLabel = (t: Translate, value: string) => lookup(SEVERITY, t, value);
export const confidenceLabel = (t: Translate, value: string) => lookup(CONFIDENCE, t, value);
export const safeModeLabel = (t: Translate, value: string) => lookup(SAFE_MODE, t, value);
export const diffModeLabel = (t: Translate, value: string) => lookup(DIFF_MODE, t, value);
export const riskLabel = (t: Translate, value: string) => lookup(RISK, t, value);

const VERDICT: Table = {
  included: "preview.explain.verdict.included",
  excluded: "preview.explain.verdict.excluded",
  not_in_diff: "preview.explain.verdict.not_in_diff",
  not_planned: "preview.explain.verdict.not_planned",
};

export const verdictLabel = (t: Translate, value: string) => lookup(VERDICT, t, value);

const PRESET_NAMES: Table = {
  "Claude Code": "enum.preset.claude-code",
  ChatGPT: "enum.preset.chatgpt",
  "Code Review": "enum.preset.code-review",
  "Security Audit": "enum.preset.security-audit",
  Онбординг: "enum.preset.onboarding",
  "PR Review": "enum.preset.pr-review",
};

const PROFILE_NAMES: Table = {
  quick: "enum.profile.quick",
  full: "enum.profile.full",
  ai_review: "enum.profile.ai_review",
  security: "enum.profile.security",
  minimal: "enum.profile.minimal",
};

/** The backend sends a profile's stable key and an English label that is never shown. */
export const profileLabel = (t: Translate, key: string) => lookup(PROFILE_NAMES, t, key);
/** The backend names a preset by a fixed string; this is the name the user sees. */
export const presetLabel = (t: Translate, name: string) => lookup(PRESET_NAMES, t, name);
