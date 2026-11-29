import type { TranslationKey } from "@/i18n/translate";
import { useT } from "@/i18n/useT";
import { Callout } from "@/ui/layout";

export function IssueList({ issues }: { issues: readonly TranslationKey[] }) {
  const t = useT();
  if (issues.length === 0) return null;
  return (
    <div className="flex flex-col gap-1.5">
      {issues.map((issue) => (
        <Callout key={issue} tone="warning">
          {t(issue)}
        </Callout>
      ))}
    </div>
  );
}
