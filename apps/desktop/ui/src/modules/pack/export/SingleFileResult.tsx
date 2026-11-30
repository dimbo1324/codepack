import { ExternalLink, FolderOpen } from "lucide-react";

import { openFile } from "@/api/client";
import type { SingleFileFinishedEvent } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { describeCommandError, eventFailure } from "@/lib/commandErrors";
import { formatBytes, formatCompact, formatCount } from "@/lib/format";
import { revealPath } from "@/store/reveal";
import { reportError } from "@/store/toasts";
import { Callout, Stat, StatRow } from "@/ui/layout";

export function SingleFileResultView({ result }: { result: SingleFileFinishedEvent }) {
  const t = useT();
  const language = useLanguage();
  const paths = result.output_paths;

  const open = (path: string) =>
    void openFile(path).catch((error: unknown) => reportError("result.openFailed", error));

  return (
    <div className="flex flex-col gap-3" data-testid="onefile-result">
      {result.error ? (
        <Callout tone="danger">{describeCommandError(t, eventFailure(result))}</Callout>
      ) : result.cancelled ? (
        <Callout tone="warning">{t("onefile.cancelled")}</Callout>
      ) : (
        <Callout tone="success">
          {paths.length > 1
            ? t("onefile.finishedParts", { count: paths.length })
            : t("onefile.finished")}
        </Callout>
      )}
      <StatRow>
        <Stat
          label={t("onefile.result.files")}
          value={formatCount(result.files_written, language)}
        />
        <Stat label={t("onefile.result.size")} value={formatBytes(result.output_bytes, language)} />
        <Stat
          label={t("preview.stat.tokens")}
          value={formatCompact(result.estimated_tokens, language)}
        />
        <Stat
          label={t("onefile.result.redacted")}
          value={result.redacted_substitutions}
          tone={result.redacted_substitutions > 0 ? "accent" : "neutral"}
        />
        <Stat
          label={t("onefile.result.skipped")}
          value={
            result.skipped_binary +
            result.skipped_too_large +
            result.skipped_unreadable +
            result.excluded_by_plan
          }
          hint={t("onefile.result.skippedDetail", {
            binary: result.skipped_binary,
            large: result.skipped_too_large,
            unreadable: result.skipped_unreadable,
            plan: result.excluded_by_plan,
          })}
        />
      </StatRow>
      {paths.length > 0 && (
        <ul className="flex max-h-48 flex-col gap-1.5 overflow-auto">
          {paths.map((path) => (
            <li key={path} className="flex flex-wrap items-center gap-2">
              <span
                className="num selectable min-w-0 flex-1 truncate text-[length:var(--text-xs)] text-fg-2"
                title={path}
              >
                {path}
              </span>
              <button type="button" className="btn btn-sm" onClick={() => open(path)}>
                <ExternalLink className="size-3" aria-hidden />
                {t("onefile.open")}
              </button>
              <button type="button" className="btn btn-sm" onClick={() => revealPath(path)}>
                <FolderOpen className="size-3" aria-hidden />
                {t("onefile.reveal")}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
