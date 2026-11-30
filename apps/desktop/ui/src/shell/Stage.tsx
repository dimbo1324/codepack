import { ChevronLeft, ChevronRight } from "lucide-react";
import { Suspense, useState } from "react";

import { slideTopicId } from "@/i18n/help/topics";
import { useT } from "@/i18n/useT";
import { cn } from "@/lib/cn";
import { ordinal } from "@/modules/resolve";
import { SlideActiveContext } from "@/modules/slideContext";
import type { ModuleDescriptor } from "@/modules/types";
import { HelpHint } from "@/ui/HelpHint";

import {
  advance,
  type CarouselPosition,
  initialPosition,
  normalizeIndex,
  settle,
} from "./carousel";

interface StageProps {
  module: ModuleDescriptor;
  activeIndex: number;
  /** The signed step that caused the last move (wings, arrows), if any. */
  lastStep: number | undefined;
  onStep(step: 1 | -1): void;
}

function animationClass(position: CarouselPosition, index: number): string {
  if (position.previous === null) return "";
  if (index === position.active)
    return position.direction > 0 ? "enter-from-right" : "enter-from-left";
  if (index === position.previous)
    return position.direction > 0 ? "leave-to-left" : "leave-to-right";
  return "";
}

/**
 * One module's ring of cards. Mounted per module (keyed by id), so switching modules
 * starts a fresh ring with its own entrance animation. A slide stays mounted after its
 * first visit, so local state — a search box, a scroll position — survives leaving it.
 */
export function Stage({ module, activeIndex, lastStep, onStep }: StageProps) {
  const t = useT();
  const count = module.slides.length;
  const [position, setPosition] = useState<CarouselPosition>(() => initialPosition(activeIndex));
  const [visited, setVisited] = useState<ReadonlySet<number>>(() => new Set([activeIndex]));

  // Derived during render rather than in an effect: the carousel follows the store's
  // active index, recording where it came from for the slide animation.
  if (position.active !== activeIndex) {
    setPosition(advance(position, activeIndex, count, lastStep));
    setVisited(new Set(visited).add(activeIndex));
  }

  const prev = module.slides[normalizeIndex(activeIndex - 1, count)];
  const next = module.slides[normalizeIndex(activeIndex + 1, count)];
  const prevHint = activeIndex === 0 ? t("shell.wrapToLast") : prev ? t(prev.titleKey) : "";
  const nextHint =
    activeIndex === count - 1 ? t("shell.wrapToFirst") : next ? t(next.titleKey) : "";

  return (
    <div className="module-enter grid min-h-0 flex-1 grid-cols-[var(--layout-wing)_minmax(0,1fr)_var(--layout-wing)] gap-1 px-1 py-2">
      <Wing
        side="prev"
        label={t("shell.prev")}
        hint={prevHint}
        index={normalizeIndex(activeIndex - 1, count)}
        onClick={() => onStep(-1)}
      />
      <main
        className="relative min-h-0 min-w-0 overflow-hidden"
        aria-roledescription="carousel"
        aria-label={t(module.titleKey)}
      >
        {module.slides.map((slide, index) => {
          const isActive = index === position.active;
          const isLeaving = index === position.previous;
          if (!visited.has(index) && !isActive) return null;
          const Icon = slide.icon;
          const topic = slideTopicId(module.id, slide.id);
          return (
            <section
              key={slide.id}
              data-slide-id={slide.id}
              aria-roledescription="slide"
              aria-label={`${ordinal(index)} · ${t(slide.titleKey)}`}
              aria-hidden={!isActive}
              inert={!isActive}
              onAnimationEnd={(event) => {
                if (isLeaving && event.target === event.currentTarget)
                  setPosition((current) => settle(current, index));
              }}
              className={cn(
                "absolute inset-0 flex min-h-0 flex-col overflow-hidden rounded-[var(--radius-lg)] border border-line bg-surface-1 shadow-[var(--shadow)]",
                animationClass(position, index),
                !isActive && !isLeaving && "invisible",
              )}
              style={{ zIndex: isActive ? 2 : 1 }}
            >
              <header className="flex shrink-0 items-center gap-4 border-b border-line px-5 py-3">
                <span className="num text-[length:var(--text-index)] leading-none font-light text-accent">
                  {ordinal(index)}
                </span>
                <span className="h-8 w-px bg-line" aria-hidden />
                <div className="min-w-0">
                  <h2 className="flex items-center gap-2 text-[length:var(--text-xl)] leading-tight font-semibold tracking-tight">
                    <Icon className="size-4 text-fg-3" aria-hidden />
                    {t(slide.titleKey)}
                    {topic && <HelpHint topic={topic} about={t(slide.titleKey)} />}
                  </h2>
                </div>
              </header>
              <div className="min-h-0 flex-1 overflow-auto overscroll-contain [scrollbar-gutter:stable]">
                <div className="mx-auto flex h-full max-w-[var(--layout-content-max)] flex-col px-6 py-5">
                  <SlideActiveContext.Provider value={isActive}>
                    <Suspense fallback={null}>
                      <slide.Component />
                    </Suspense>
                  </SlideActiveContext.Provider>
                </div>
              </div>
            </section>
          );
        })}
      </main>
      <Wing
        side="next"
        label={t("shell.next")}
        hint={nextHint}
        index={normalizeIndex(activeIndex + 1, count)}
        onClick={() => onStep(1)}
      />
    </div>
  );
}

interface WingProps {
  side: "prev" | "next";
  label: string;
  hint: string;
  index: number;
  onClick(): void;
}

function Wing({ side, label, hint, index, onClick }: WingProps) {
  const Icon = side === "prev" ? ChevronLeft : ChevronRight;
  return (
    <button
      type="button"
      onClick={onClick}
      aria-label={label}
      title={`${label}: ${hint}`}
      className="group flex flex-col items-center justify-center gap-2 rounded-[var(--radius-md)] text-fg-3 transition-colors hover:bg-surface-2 hover:text-fg"
    >
      <Icon className="size-5" aria-hidden />
      <span className="num text-[length:var(--text-2xs)] opacity-60 group-hover:text-accent group-hover:opacity-100">
        {ordinal(index)}
      </span>
    </button>
  );
}
