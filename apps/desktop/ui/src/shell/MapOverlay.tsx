import { X } from "lucide-react";
import { useEffect, useRef } from "react";

import type { TranslationKey } from "@/i18n/translate";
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

const SHORTCUTS: { keys: string; labelKey: TranslationKey }[] = [
  { keys: "← →", labelKey: "shell.key.slides" },
  { keys: "1 … 9", labelKey: "shell.key.slideN" },
  { keys: "Alt 1 … 9", labelKey: "shell.key.moduleN" },
  { keys: "M", labelKey: "shell.key.map" },
  { keys: "F", labelKey: "shell.key.focus" },
  { keys: "Ctrl + − 0", labelKey: "shell.key.zoom" },
  { keys: "Esc", labelKey: "shell.key.escape" },
];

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
          <div>
            <h2 className="text-[length:var(--text-lg)] font-semibold">{t("shell.map.title")}</h2>
            <p className="text-[length:var(--text-xs)] text-fg-3">{t("shell.map.subtitle")}</p>
          </div>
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
                    <span className="flex items-center justify-between gap-2 text-[length:var(--text-sm)] font-medium">
                      {t(entry.titleKey)}
                      <span className="kbd">Alt {index + 1}</span>
                    </span>
                    <span className="block text-[length:var(--text-xs)] text-fg-3">
                      {t(entry.descriptionKey)}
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
                      {current ? (
                        <span className="badge badge-accent">{t("shell.active")}</span>
                      ) : (
                        index < 9 && <span className="kbd">{index + 1}</span>
                      )}
                    </span>
                    <span className="text-[length:var(--text-sm)] font-semibold">
                      {t(slide.titleKey)}
                    </span>
                    <span className="text-[length:var(--text-xs)] text-fg-3">
                      {t(slide.descriptionKey)}
                    </span>
                  </button>
                );
              })}
            </div>
            <p className="eyebrow pt-5 pb-2">{t("shell.map.shortcuts")}</p>
            <dl className="grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1.5 text-[length:var(--text-xs)]">
              {SHORTCUTS.map((shortcut) => (
                <div key={shortcut.labelKey} className="contents">
                  <dt>
                    <span className="kbd">{shortcut.keys}</span>
                  </dt>
                  <dd className="text-fg-2">{t(shortcut.labelKey)}</dd>
                </div>
              ))}
            </dl>
          </section>
        </div>
      </div>
    </div>
  );
}
