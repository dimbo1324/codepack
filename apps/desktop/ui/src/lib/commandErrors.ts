// A failing command rejects with `{ message, code? }`. A code the backend names picks a
// sentence in the interface language; the backend's English message is the fallback for
// an error that has no code or one this table has not heard of.
import type { CommandError } from "@/api/types";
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

interface FailedEvent {
  error: string | null;
  error_code?: string | null;
}

export function eventFailure(event: FailedEvent): CommandError | null {
  if (event.error === null) return null;
  return event.error_code
    ? { message: event.error, code: event.error_code }
    : { message: event.error };
}
