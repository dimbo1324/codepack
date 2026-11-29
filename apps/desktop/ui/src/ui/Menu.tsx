import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";

import { cn } from "@/lib/cn";

import { useDocumentKeys } from "./useDocumentKeys";

export interface MenuItem {
  id: string;
  label: string;
  disabled?: boolean;
  danger?: boolean;
  /** Draws a divider above this item. */
  separated?: boolean;
  onSelect(): void;
}

interface MenuProps {
  label: string;
  anchor: { top: number; bottom: number; left: number; right: number };
  items: ReadonlyArray<MenuItem>;
  header?: ReactNode;
  closeLabel: string;
  onClose(): void;
}

const GAP = 4;
const MARGIN = 8;

/**
 * A popup menu under the control that opened it. Disabled items stay focusable and are
 * announced as disabled, so the keyboard can still read why. Closing returns focus to
 * wherever it was.
 */
export function Menu({ label, anchor, items, header, closeLabel, onClose }: MenuProps) {
  const ref = useRef<HTMLDivElement | null>(null);
  const [place, setPlace] = useState({ top: anchor.bottom + GAP, left: MARGIN });

  useLayoutEffect(() => {
    const element = ref.current;
    if (!element) return;
    const { offsetWidth: width, offsetHeight: height } = element;
    const below = anchor.bottom + GAP;
    const fitsBelow = below + height <= window.innerHeight - MARGIN;
    // Hangs from the control's right edge, or from its left one where that would leave
    // the window.
    const fromRight = anchor.right - width;
    const preferred = fromRight < MARGIN ? anchor.left : fromRight;
    setPlace({
      top: fitsBelow ? below : Math.max(MARGIN, anchor.top - GAP - height),
      left: Math.max(MARGIN, Math.min(preferred, window.innerWidth - width - MARGIN)),
    });
  }, [anchor]);

  useEffect(() => {
    const previous = document.activeElement;
    ref.current?.querySelector<HTMLElement>("[role='menuitem']")?.focus();
    return () => {
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, []);

  useDocumentKeys((event) => {
    const entries = [...(ref.current?.querySelectorAll<HTMLElement>("[role='menuitem']") ?? [])];
    const current = entries.indexOf(document.activeElement as HTMLElement);
    const focusAt = (index: number) => entries[(index + entries.length) % entries.length]?.focus();
    switch (event.key) {
      case "ArrowDown":
        focusAt(current + 1);
        break;
      case "ArrowUp":
        focusAt(current - 1);
        break;
      case "Home":
        focusAt(0);
        break;
      case "End":
        focusAt(entries.length - 1);
        break;
      case "Escape":
      case "Tab":
        onClose();
        break;
      case "ArrowLeft":
      case "ArrowRight":
        break;
      default:
        return;
    }
    event.preventDefault();
    event.stopPropagation();
  });

  return createPortal(
    <div data-overlay="menu">
      <button
        type="button"
        tabIndex={-1}
        aria-label={closeLabel}
        className="fixed inset-0 z-[62] cursor-default"
        onClick={onClose}
      />
      <div
        ref={ref}
        className="pop-in fixed z-[63] flex max-w-[340px] min-w-[230px] flex-col rounded-[var(--radius-md)] border border-line-strong bg-surface-1 p-1 shadow-[var(--shadow)]"
        style={{ top: place.top, left: place.left }}
      >
        {header && <div className="border-b border-line px-2 py-1.5">{header}</div>}
        <div role="menu" aria-label={label} className="flex flex-col">
          {items.map((item) => (
            <button
              key={item.id}
              type="button"
              role="menuitem"
              tabIndex={-1}
              aria-disabled={item.disabled || undefined}
              onClick={() => {
                if (!item.disabled) item.onSelect();
              }}
              className={cn(
                "rounded-[var(--radius-sm)] px-2 py-1.5 text-left text-[length:var(--text-sm)] outline-offset-[-2px]",
                item.separated && "mt-1 border-t border-line",
                item.danger && "text-danger",
                item.disabled ? "cursor-not-allowed opacity-45" : "hover:bg-surface-3",
              )}
            >
              {item.label}
            </button>
          ))}
        </div>
      </div>
    </div>,
    document.body,
  );
}
