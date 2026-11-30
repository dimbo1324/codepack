// A failing process command rejects with `{ code, message }`. The code picks the human
// sentence; the backend's message is shown beside it, never instead of it.
import type { Translate, TranslationKey } from "@/i18n/translate";

const ERROR_KEYS: Record<string, TranslationKey> = {
  elevated: "system.error.elevated",
  protected: "system.error.protected",
  identity_changed: "system.error.identity_changed",
  not_found: "system.error.not_found",
  access_denied: "system.error.access_denied",
  no_window: "system.error.no_window",
  unsupported: "system.error.unsupported",
  os: "system.error.os",
  already_suspended: "system.error.already_suspended",
  not_suspended: "system.error.not_suspended",
};

export function errorCode(error: unknown): string | null {
  if (typeof error !== "object" || error === null || !("code" in error)) return null;
  const { code } = error as { code: unknown };
  return typeof code === "string" ? code : null;
}

export function processErrorText(t: Translate, code: string | null): string {
  const key = code === null ? undefined : ERROR_KEYS[code];
  return key ? t(key) : t("system.error.unknown");
}

/** The backend's own words, in English, follow the sentence only when the sentence cannot
 * stand alone: an operating-system error or a code this table has not heard of. */
export function withBackendDetail(text: string, error: unknown): string {
  const message =
    typeof error === "object" && error !== null && "message" in error
      ? String((error as { message: unknown }).message)
      : String(error);
  return message ? `${text} (${message})` : text;
}

export function describeProcessError(t: Translate, error: unknown): string {
  const code = errorCode(error);
  const text = processErrorText(t, code);
  const complete = code !== null && code !== "os" && code in ERROR_KEYS;
  return complete ? text : withBackendDetail(text, error);
}
