import { Maximize2, Minimize2, Minus, Plus, ShieldCheck } from "lucide-react";

import { useT } from "@/i18n/useT";
import { cn } from "@/lib/cn";
import { ordinal } from "@/modules/resolve";
import type { ModuleDescriptor } from "@/modules/types";
import { useShell } from "@/store/shell";
import { canZoomIn, canZoomOut, resetZoom, useZoom, zoomIn, zoomOut } from "@/store/zoom";

import { trackFraction } from "./carousel";

interface DockProps {
  module: ModuleDescriptor;
  activeIndex: number;
  onSlide(index: number): void;
}

const PERCENT = 100;
const ignore = () => undefined;

/** The bottom strip: where you are (a rail of ticks with a travelling marker), and the
 * window-level controls — focus mode and zoom. */
export function Dock({ module, activeIndex, onSlide }: DockProps) {
  const t = useT();
  const focused = useShell((state) => state.focused);
  const setFocused = useShell((state) => state.setFocused);
  const appInfo = useShell((state) => state.appInfo);
  const zoom = useZoom((state) => state.current);
  const zoomAuto = useZoom((state) => state.auto);
  const count = module.slides.length;
  const active = module.slides[activeIndex];

  return (
    <footer className="relative z-30 flex h-[var(--layout-dock)] shrink-0 items-center gap-4 border-t border-line bg-surface-1/80 px-3 backdrop-blur">
      <div className="flex w-56 shrink-0 items-baseline gap-2">
        <span className="num text-[length:var(--text-sm)] text-accent" data-testid="dock-position">
          {ordinal(activeIndex)}
          <span className="text-fg-3">/{ordinal(count - 1)}</span>
        </span>
        <span className="truncate text-[length:var(--text-sm)] font-medium">
          {active ? t(active.titleKey) : ""}
        </span>
      </div>

      <nav
        aria-label={t(module.titleKey)}
        className="relative flex min-w-0 flex-1 items-center justify-center"
      >
        <div className="relative flex items-center gap-1">
          {module.slides.map((slide, index) => {
            const current = index === activeIndex;
            return (
              <button
                key={slide.id}
                type="button"
                onClick={() => onSlide(index)}
                aria-current={current ? "step" : undefined}
                aria-label={`${ordinal(index)} · ${t(slide.titleKey)}`}
                title={`${t(slide.titleKey)} (${index + 1})`}
                className="group flex h-7 items-center px-0.5"
              >
                <span
                  className={cn(
                    "block h-[5px] rounded-[2px] transition-[width,background-color] duration-300",
                    current ? "w-10 bg-accent" : "w-5 bg-line-strong group-hover:bg-fg-3",
                  )}
                />
              </button>
            );
          })}
          <span
            aria-hidden
            className="pointer-events-none absolute -bottom-1 h-px bg-accent-line transition-[left] duration-300"
            style={{ left: `${trackFraction(activeIndex, count) * 100}%`, width: 1 }}
          />
        </div>
      </nav>

      <div className="flex w-56 shrink-0 items-center justify-end gap-1.5">
        <span
          className="hidden items-center gap-1 text-[length:var(--text-2xs)] text-fg-3 lg:flex"
          title={t("shell.local")}
        >
          <ShieldCheck className="size-3" aria-hidden />
          {appInfo ? t("shell.version", { version: appInfo.version }) : null}
        </span>
        <div className="flex items-center rounded-[var(--radius-sm)] border border-line">
          <button
            type="button"
            className="grid size-6 place-items-center text-fg-3 hover:text-fg disabled:opacity-40"
            aria-label={t("zoom.out")}
            title={t("zoom.out")}
            disabled={!canZoomOut(zoom)}
            onClick={() => void zoomOut().catch(ignore)}
          >
            <Minus className="size-3" aria-hidden />
          </button>
          <button
            type="button"
            className="num px-1 text-[length:var(--text-2xs)] text-fg-2 hover:text-fg"
            title={zoomAuto ? t("zoom.auto") : t("zoom.reset")}
            onClick={() => void resetZoom().catch(ignore)}
          >
            {Math.round(zoom * PERCENT)}%{zoomAuto ? ` ${t("zoom.autoMark")}` : ""}
          </button>
          <button
            type="button"
            className="grid size-6 place-items-center text-fg-3 hover:text-fg disabled:opacity-40"
            aria-label={t("zoom.in")}
            title={t("zoom.in")}
            disabled={!canZoomIn(zoom)}
            onClick={() => void zoomIn().catch(ignore)}
          >
            <Plus className="size-3" aria-hidden />
          </button>
        </div>
        <button
          type="button"
          className="btn btn-ghost btn-sm btn-icon"
          aria-pressed={focused}
          aria-label={focused ? t("shell.restore") : t("shell.maximize")}
          title={focused ? t("shell.restore") : t("shell.maximize")}
          onClick={() => setFocused(!focused)}
        >
          {focused ? (
            <Minimize2 className="size-3.5" aria-hidden />
          ) : (
            <Maximize2 className="size-3.5" aria-hidden />
          )}
        </button>
      </div>
    </footer>
  );
}
