// A failing command rejects with `{ message, code? }`. A code the backend names picks a
// sentence in the interface language; the backend's English message is the fallback for
// an error that has no code or one this table has not heard of.
import { isTranslationKey, type Translate } from "@/i18n/translate";

function readString(error: unknown, field: "code" | "message"): string | null {
  if (typeof error !== "object" || error === null || !(field in error)) return null;
  const value = (error as Record<string, unknown>)[field];
  return typeof value === "string" ? value : null;
}

export function commandErrorMessage(error: unknown): string {
  return readString(error, "message") ?? String(error);
}

export function describeCommandError(t: Translate, error: unknown): string {
  const code = readString(error, "code");
  const key = code === null ? null : `error.${code}`;
  return key !== null && isTranslationKey(key) ? t(key) : commandErrorMessage(error);
}
