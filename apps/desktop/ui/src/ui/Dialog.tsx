import { type ReactNode, useEffect, useId, useRef } from "react";
import { createPortal } from "react-dom";

import { useDocumentKeys } from "./useDocumentKeys";

interface ConfirmDialogProps {
  title: ReactNode;
  children: ReactNode;
  confirmLabel: string;
  cancelLabel: string;
  danger?: boolean;
  onConfirm(): void;
  onCancel(): void;
}

const FOCUSABLE =
  "button:not([disabled]),[href],input,select,textarea,[tabindex]:not([tabindex='-1'])";

/**
 * A modal question. Focus starts on Cancel and cannot leave the dialog; Escape cancels;
 * closing returns focus to wherever it was.
 */
export function ConfirmDialog({
  title,
  children,
  confirmLabel,
  cancelLabel,
  danger = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const ref = useRef<HTMLDivElement | null>(null);
  const cancelRef = useRef<HTMLButtonElement | null>(null);
  const titleId = useId();
  const bodyId = useId();

  useEffect(() => {
    const previous = document.activeElement;
    cancelRef.current?.focus();
    return () => {
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, []);

  useDocumentKeys((event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      onCancel();
      return;
    }
    if (event.key !== "Tab") return;
    const entries = [...(ref.current?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? [])];
    const first = entries[0];
    const last = entries[entries.length - 1];
    if (!first || !last) return;
    const inside = ref.current?.contains(document.activeElement) === true;
    if (event.shiftKey && (document.activeElement === first || !inside)) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && (document.activeElement === last || !inside)) {
      event.preventDefault();
      first.focus();
    }
  });

  return createPortal(
    <div data-overlay="dialog" className="fixed inset-0 z-[65] grid place-items-center p-6">
      <div
        aria-hidden
        data-testid="dialog-scrim"
        className="fade-in absolute inset-0 bg-[var(--scrim)]"
        onMouseDown={(event) => event.preventDefault()}
      />
      <div
        ref={ref}
        role="alertdialog"
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={bodyId}
        tabIndex={-1}
        className="pop-in relative flex max-h-full w-full max-w-lg flex-col overflow-hidden rounded-[var(--radius-lg)] border border-line bg-surface-1 shadow-[var(--shadow)]"
      >
        <h2
          id={titleId}
          className="border-b border-line px-5 py-3 text-[length:var(--text-lg)] font-semibold"
        >
          {title}
        </h2>
        <div id={bodyId} className="flex min-h-0 flex-col gap-3 overflow-auto px-5 py-4">
          {children}
        </div>
        <div className="flex flex-wrap justify-end gap-2 border-t border-line px-5 py-3">
          <button ref={cancelRef} type="button" className="btn" onClick={onCancel}>
            {cancelLabel}
          </button>
          <button
            type="button"
            className={danger ? "btn btn-danger" : "btn btn-primary"}
            onClick={onConfirm}
          >
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
