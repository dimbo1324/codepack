import { X } from "lucide-react";
import { useEffect, useRef } from "react";

import { useT } from "@/i18n/useT";
import { cn } from "@/lib/cn";
import { ordinal } from "@/modules/resolve";
import type { ModuleDescriptor } from "@/modules/types";

interface MapOverlayProps {
  modules: ReadonlyArray<ModuleDescriptor>;
  moduleIndex: number;
  slideIndex: number;
  onModule(index: number): void;
  onSlide(index: number): void;
  onClose(): void;
}

export function MapOverlay({
  modules,
  moduleIndex,
  slideIndex,
  onModule,
  onSlide,
  onClose,
}: MapOverlayProps) {
  const t = useT();
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const module = modules[moduleIndex];

  useEffect(() => {
    closeRef.current?.focus();
  }, []);

  if (!module) return null;

  return (
    <div
      className="fixed inset-0 z-50 grid place-items-center p-6"
      role="dialog"
      aria-modal="true"
      aria-label={t("shell.map.title")}
    >
      <button
        type="button"
        aria-label={t("shell.map.close")}
        onClick={onClose}
        className="fade-in absolute inset-0 bg-[var(--scrim)] backdrop-blur-sm"
      />
      <div className="pop-in relative flex max-h-full w-full max-w-5xl flex-col overflow-hidden rounded-[var(--radius-lg)] border border-line bg-surface-1 shadow-[var(--shadow)]">
        <header className="flex items-center justify-between border-b border-line px-5 py-3">
          <h2 className="text-[length:var(--text-lg)] font-semibold">{t("shell.map.title")}</h2>
          <button
            ref={closeRef}
            type="button"
            className="btn btn-ghost btn-icon"
            onClick={onClose}
            aria-label={t("shell.map.close")}
          >
            <X className="size-4" aria-hidden />
          </button>
        </header>
        <div className="grid min-h-0 flex-1 grid-cols-[var(--layout-sidebar)_1fr] overflow-hidden">
          <section
            className="flex flex-col gap-1 overflow-auto border-r border-line p-3"
            aria-label={t("shell.map.modules")}
          >
            <p className="eyebrow px-2 pb-1">{t("shell.map.modules")}</p>
            {modules.map((entry, index) => {
              const Icon = entry.icon;
              const current = index === moduleIndex;
              return (
                <button
                  key={entry.id}
                  type="button"
                  onClick={() => onModule(index)}
                  aria-current={current ? "true" : undefined}
                  className={cn(
                    "flex items-start gap-2.5 rounded-[var(--radius-sm)] px-2 py-2 text-left transition-colors",
                    current ? "bg-accent-soft" : "hover:bg-surface-2",
                  )}
                >
                  <Icon
                    className={cn("mt-0.5 size-4 shrink-0", current ? "text-accent" : "text-fg-3")}
                    aria-hidden
                  />
                  <span className="min-w-0 flex-1">
                    <span className="block text-[length:var(--text-sm)] font-medium">
                      {t(entry.titleKey)}
                    </span>
                  </span>
                </button>
              );
            })}
          </section>
          <section
            className="overflow-auto p-4"
            aria-label={t("shell.map.slides", { module: t(module.titleKey) })}
          >
            <p className="eyebrow pb-2">{t("shell.map.slides", { module: t(module.titleKey) })}</p>
            <div className="grid grid-cols-[repeat(auto-fill,minmax(200px,1fr))] gap-2">
              {module.slides.map((slide, index) => {
                const current = index === slideIndex;
                return (
                  <button
                    key={slide.id}
                    type="button"
                    onClick={() => onSlide(index)}
                    className={cn(
                      "flex flex-col gap-1 rounded-[var(--radius-md)] border p-3 text-left transition-colors",
                      current
                        ? "border-accent bg-accent-soft"
                        : "border-line bg-surface-2 hover:border-line-strong",
                    )}
                  >
                    <span className="flex items-center justify-between">
                      <span className="num text-[length:var(--text-lg)] font-light text-accent">
                        {ordinal(index)}
                      </span>
                      {current && <span className="badge badge-accent">{t("shell.active")}</span>}
                    </span>
                    <span className="text-[length:var(--text-sm)] font-semibold">
                      {t(slide.titleKey)}
                    </span>
                  </button>
                );
              })}
            </div>
          </section>
        </div>
      </div>
    </div>
  );
}
