import { CircleHelp } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import { createPortal } from "react-dom";

import { GUIDE } from "@/i18n/guide";
import { helpTopic, type HelpTopicId } from "@/i18n/help/topics";
import { useLanguage, useT } from "@/i18n/useT";
import { cn } from "@/lib/cn";
import { openGuideAt } from "@/store/guide";

import { Dialog } from "./Dialog";
import { RichText } from "./RichText";

interface HelpHintProps {
  topic: HelpTopicId;
  /** The name of what this explains; it titles the dialog and names the button. Without
   * one the title of the Guide section is used. */
  about?: string;
  className?: string;
}

interface TipPosition {
  left: number;
  top: number;
}

const TIP_WIDTH = 288;
const TIP_GAP = 6;
const VIEWPORT_MARGIN = 8;

/** A mouse click focuses the button too, and a dialog returns focus to it when it closes;
 * only keyboard focus should pop the tooltip. Where the browser cannot tell, show it. */
function isKeyboardFocus(element: HTMLElement): boolean {
  try {
    return element.matches(":focus-visible");
  } catch {
    return true;
  }
}

/**
 * The question mark in a circle. Hover or focus shows a short tooltip; a click opens a
 * dialog with the fuller explanation and a link to the matching Guide section.
 */
export function HelpHint({ topic, about, className }: HelpHintProps) {
  const t = useT();
  const language = useLanguage();
  const tipId = useId();
  const button = useRef<HTMLButtonElement | null>(null);
  const [tip, setTip] = useState<TipPosition | null>(null);
  const [open, setOpen] = useState(false);
  const entry = helpTopic(t, topic);
  const name = about ?? GUIDE[language][entry.guideAnchor].title;

  const showTip = () => {
    const rect = button.current?.getBoundingClientRect();
    if (!rect) return;
    const left = Math.min(
      Math.max(VIEWPORT_MARGIN, rect.left + rect.width / 2 - TIP_WIDTH / 2),
      window.innerWidth - TIP_WIDTH - VIEWPORT_MARGIN,
    );
    setTip({ left, top: rect.bottom + TIP_GAP });
  };

  useEffect(() => {
    if (!tip) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      event.stopPropagation();
      setTip(null);
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [tip]);

  return (
    <>
      <button
        ref={button}
        type="button"
        aria-label={t("help.about", { name })}
        aria-describedby={tip ? tipId : undefined}
        data-help-topic={topic}
        className={cn(
          "inline-grid size-4 shrink-0 place-items-center rounded-full text-fg-3 transition-colors hover:text-accent focus-visible:text-accent",
          className,
        )}
        onMouseEnter={showTip}
        onMouseLeave={() => setTip(null)}
        onFocus={(event) => {
          if (isKeyboardFocus(event.currentTarget)) showTip();
        }}
        onBlur={() => setTip(null)}
        onClick={() => {
          setTip(null);
          setOpen(true);
        }}
      >
        <CircleHelp className="size-3.5" aria-hidden />
      </button>
      {tip &&
        createPortal(
          <div
            id={tipId}
            role="tooltip"
            style={{ left: tip.left, top: tip.top, width: TIP_WIDTH }}
            className="fade-in pointer-events-none fixed z-[70] rounded-[var(--radius-sm)] border border-line bg-surface-1 px-2.5 py-1.5 text-[length:var(--text-xs)] font-normal text-fg-2 shadow-[var(--shadow)]"
          >
            {entry.short}
          </div>,
          document.body,
        )}
      {open && <HelpDialog topic={topic} title={name} onClose={() => setOpen(false)} />}
    </>
  );
}

interface HelpDialogProps {
  topic: HelpTopicId;
  title: string;
  onClose(): void;
}

/** The fuller explanation of one help topic, with the way into the Guide. */
export function HelpDialog({ topic, title, onClose }: HelpDialogProps) {
  const t = useT();
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const entry = helpTopic(t, topic);

  return (
    <Dialog
      title={title}
      initialFocus={closeRef}
      onClose={onClose}
      footer={
        <>
          <button ref={closeRef} type="button" className="btn" onClick={onClose}>
            {t("help.close")}
          </button>
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => {
              onClose();
              openGuideAt(entry.guideAnchor);
            }}
          >
            {t("help.openGuide")}
          </button>
        </>
      }
    >
      <div className="selectable flex flex-col gap-3 text-[length:var(--text-sm)] text-fg-2">
        <p className="font-medium text-fg">{entry.short}</p>
        <RichText text={entry.body} />
      </div>
    </Dialog>
  );
}
