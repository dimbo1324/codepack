import type { ReactNode } from "react";

import { useT } from "@/i18n/useT";

/** A value past its "heavy" threshold: marked by weight and colour, and said in words for
 * those who cannot rely on colour. */
export function HeavyValue({ heavy, children }: { heavy: boolean; children: ReactNode }) {
  const t = useT();
  if (!heavy) return <>{children}</>;
  return (
    <span className="font-semibold text-warning" data-heavy="true" title={t("system.heavy")}>
      {children}
      <span className="sr-only"> ({t("system.heavy")})</span>
    </span>
  );
}
