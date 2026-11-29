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
