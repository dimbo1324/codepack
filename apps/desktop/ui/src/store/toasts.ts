// One queue for transient notices. A toast stores its translation key, not text, so a
// danger toast that outlives a language switch is re-rendered in the new language.
import { create } from "zustand";

import type { TranslationKey, TranslationParams } from "@/i18n/translate";

export type ToastTone = "info" | "success" | "warning" | "danger";

export interface Toast {
  id: number;
  tone: ToastTone;
  titleKey: TranslationKey;
  params?: TranslationParams;
  /** Untranslated supporting text — a backend error, a path — shown verbatim. */
  detail?: string;
  action?: ToastAction;
}

export interface ToastAction {
  labelKey: TranslationKey;
  onClick(): void;
}

interface ToastState {
  items: Toast[];
  push(tone: ToastTone, titleKey: TranslationKey, options?: ToastOptions): number;
  dismiss(id: number): void;
}

export interface ToastOptions {
  params?: TranslationParams;
  detail?: string;
  action?: ToastAction;
}

export const AUTO_DISMISS_MS = 4500;
const MAX_TOASTS = 5;
let nextId = 1;

export const useToasts = create<ToastState>()((set, get) => ({
  items: [],
  push(tone, titleKey, options) {
    const id = nextId++;
    set((state) => ({
      items: [...state.items, { id, tone, titleKey, ...options }].slice(-MAX_TOASTS),
    }));
    // Errors stay until dismissed: a message nobody managed to read is no message.
    if (tone !== "danger") setTimeout(() => get().dismiss(id), AUTO_DISMISS_MS);
    return id;
  },
  dismiss(id) {
    set((state) => ({ items: state.items.filter((toast) => toast.id !== id) }));
  },
}));

export function errorMessage(error: unknown): string {
  return typeof error === "object" && error !== null && "message" in error
    ? String((error as { message: unknown }).message)
    : String(error);
}

export function pushToast(tone: ToastTone, titleKey: TranslationKey, options?: ToastOptions) {
  return useToasts.getState().push(tone, titleKey, options);
}

export function reportError(titleKey: TranslationKey, error: unknown): void {
  pushToast("danger", titleKey, { detail: errorMessage(error) });
}
