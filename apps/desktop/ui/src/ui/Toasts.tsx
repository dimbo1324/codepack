import { X } from "lucide-react";

import { useT } from "@/i18n/useT";
import { cn } from "@/lib/cn";
import { type ToastTone, useToasts } from "@/store/toasts";

const BAR: Record<ToastTone, string> = {
  info: "bg-accent",
  success: "bg-success",
  warning: "bg-warning",
  danger: "bg-danger",
};

/** Written in-house rather than taken from a toast library: the production CSP forbids
 * inline styles, and the common libraries inject a `<style>` element at runtime. */
export function Toasts() {
  const t = useT();
  const items = useToasts((state) => state.items);
  const dismiss = useToasts((state) => state.dismiss);

  return (
    <div
      aria-live="polite"
      className="pointer-events-none fixed right-4 bottom-[calc(var(--layout-dock)+14px)] z-[70] flex w-[360px] max-w-[calc(100vw-2rem)] flex-col gap-2"
    >
      {items.map((toast) => (
        <div
          key={toast.id}
          role={toast.tone === "danger" ? "alert" : "status"}
          className="pop-in pointer-events-auto flex overflow-hidden rounded-[var(--radius-md)] border border-line bg-surface-1 shadow-[var(--shadow)]"
        >
          <span className={cn("w-1 shrink-0", BAR[toast.tone])} aria-hidden />
          <div className="min-w-0 flex-1 px-3 py-2">
            <p className="text-[length:var(--text-sm)] font-medium">
              {t(toast.titleKey, toast.params)}
            </p>
            {toast.detail && (
              <p className="selectable mt-0.5 break-words text-[length:var(--text-xs)] text-fg-3">
                {toast.detail}
              </p>
            )}
            {toast.action && (
              <button
                type="button"
                className="btn btn-sm mt-1.5"
                onClick={() => {
                  dismiss(toast.id);
                  toast.action?.onClick();
                }}
              >
                {t(toast.action.labelKey)}
              </button>
            )}
          </div>
          <button
            type="button"
            onClick={() => dismiss(toast.id)}
            aria-label={t("common.dismiss")}
            className="grid w-8 shrink-0 place-items-center text-fg-3 hover:text-fg"
          >
            <X className="size-3.5" aria-hidden />
          </button>
        </div>
      ))}
    </div>
  );
}
