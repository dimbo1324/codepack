import type { Language } from "@/api/types";

import { en, type TranslationKey } from "./en";
import { ru } from "./ru";

export type { TranslationKey } from "./en";
export type TranslationParams = Record<string, string | number>;
export type Translate = (key: TranslationKey, params?: TranslationParams) => string;

export const DICTIONARIES: Record<Language, Record<TranslationKey, string>> = { en, ru };

export const LANGUAGES: ReadonlyArray<{ code: Language; short: string; label: string }> = [
  { code: "en", short: "EN", label: "English" },
  { code: "ru", short: "RU", label: "Русский" },
];

const PLACEHOLDER = /\{(\w+)\}/g;

export function translate(
  language: Language,
  key: TranslationKey,
  params?: TranslationParams,
): string {
  const template = DICTIONARIES[language][key];
  if (!params) return template;
  return template.replace(PLACEHOLDER, (match, name: string) =>
    name in params ? String(params[name]) : match,
  );
}

export function isTranslationKey(value: string): value is TranslationKey {
  return value in en;
}
