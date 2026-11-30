// The engine explains why a file is in or out in English prose. These are the sentences
// it uses, matched here so a Russian reader gets Russian; a sentence this table has not
// heard of is shown as the engine wrote it, never hidden or reworded.
import type { Translate, TranslationKey } from "@/i18n/translate";

interface ReasonPattern {
  pattern: RegExp;
  key: TranslationKey;
  params?: (match: RegExpExecArray) => Record<string, string>;
}

const REASONS: ReadonlyArray<ReasonPattern> = [
  { pattern: /^high-risk credential filename$/, key: "reason.credentialFilename" },
  { pattern: /^secret-like filename$/, key: "reason.secretFilename" },
  {
    pattern: /^sensitive\/binary suffix \.(.+)$/,
    key: "reason.sensitiveSuffix",
    params: (match) => ({ suffix: match[1] ?? "" }),
  },
  {
    pattern: /^credential\/key suffix \.(.+)$/,
    key: "reason.keySuffix",
    params: (match) => ({ suffix: match[1] ?? "" }),
  },
  {
    pattern: /^\.exportignore\/custom directory rule: (.+)$/,
    key: "reason.dirRule",
    params: (match) => ({ rule: match[1] ?? "" }),
  },
  {
    pattern: /^\.exportignore\/custom file rule: (.+)$/,
    key: "reason.fileRule",
    params: (match) => ({ rule: match[1] ?? "" }),
  },
  {
    pattern: /^custom extension rule: \.(.+)$/,
    key: "reason.extensionRule",
    params: (match) => ({ suffix: match[1] ?? "" }),
  },
  { pattern: /^included by the current profile and safe mode$/, key: "reason.included" },
  { pattern: /^excluded by the current profile and safe mode$/, key: "reason.excluded" },
  {
    pattern: /^the rules include it, but the `(.+)` diff selection does not$/,
    key: "reason.notInDiff",
    params: (match) => ({ mode: match[1] ?? "" }),
  },
  {
    pattern: /^not visited: the directory (.+) was skipped$/,
    key: "reason.dirSkipped",
    params: (match) => ({ dir: match[1] ?? "" }),
  },
  {
    pattern: /^not in the plan: present on disk but not classified by this configuration$/,
    key: "reason.unclassified",
  },
  { pattern: /^not in the plan: no such file in this project$/, key: "reason.noSuchFile" },
];

export function reasonLabel(t: Translate, text: string): string {
  for (const entry of REASONS) {
    const match = entry.pattern.exec(text);
    if (match) return t(entry.key, entry.params?.(match));
  }
  return text;
}
