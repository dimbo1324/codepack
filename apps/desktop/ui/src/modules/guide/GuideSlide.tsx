import { useEffect } from "react";

import { GUIDE, GUIDE_SECTIONS } from "@/i18n/guide";
import { useLanguage, useT } from "@/i18n/useT";
import { cn } from "@/lib/cn";
import { useGuide } from "@/store/guide";
import { RichText } from "@/ui/RichText";

import { useSlideActive } from "../slideContext";

const guideDomId = (anchor: string) => `guide-${anchor}`;

export function GuideSlide() {
  const t = useT();
  const language = useLanguage();
  const active = useSlideActive();
  const anchor = useGuide((state) => state.anchor);
  const setAnchor = useGuide((state) => state.setAnchor);
  const content = GUIDE[language];

  useEffect(() => {
    if (!active || anchor === null) return;
    const frame = requestAnimationFrame(() => {
      document.getElementById(guideDomId(anchor))?.scrollIntoView({ block: "start" });
      setAnchor(null);
    });
    return () => cancelAnimationFrame(frame);
  }, [active, anchor, setAnchor]);

  const jump = (target: string) =>
    document.getElementById(guideDomId(target))?.scrollIntoView({ block: "start" });

  return (
    <div className="grid gap-8 lg:grid-cols-[14rem_minmax(0,1fr)]">
      <nav aria-label={t("guide.contents")} className="lg:sticky lg:top-0 lg:self-start">
        <p className="eyebrow pb-2">{t("guide.contents")}</p>
        <ul className="flex flex-col gap-0.5">
          {GUIDE_SECTIONS.map((section) => (
            <li key={section.anchor}>
              <button
                type="button"
                onClick={() => jump(section.anchor)}
                className={cn(
                  "w-full rounded-[var(--radius-xs)] px-2 py-1 text-left text-[length:var(--text-sm)] text-fg-2 transition-colors hover:bg-surface-2 hover:text-fg",
                  section.level === 2 && "pl-5 text-[length:var(--text-xs)]",
                )}
              >
                {content[section.anchor].title}
              </button>
            </li>
          ))}
        </ul>
      </nav>
      <div className="flex max-w-[68ch] flex-col gap-8">
        {GUIDE_SECTIONS.map((section) => {
          const entry = content[section.anchor];
          const Heading = section.level === 1 ? "h2" : "h3";
          return (
            <section key={section.anchor} id={guideDomId(section.anchor)} className="scroll-mt-2">
              <Heading
                className={cn(
                  "mb-2 font-semibold tracking-tight",
                  section.level === 1
                    ? "text-[length:var(--text-xl)]"
                    : "text-[length:var(--text-md)]",
                )}
              >
                {entry.title}
              </Heading>
              <div className="selectable flex flex-col gap-3 text-[length:var(--text-sm)] text-fg-2">
                <RichText text={entry.body} />
              </div>
            </section>
          );
        })}
      </div>
    </div>
  );
}
