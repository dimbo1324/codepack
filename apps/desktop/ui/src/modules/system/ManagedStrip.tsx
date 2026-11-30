import { Loader2, Undo2 } from "lucide-react";

import { useT } from "@/i18n/useT";
import { processKey } from "@/lib/processes";
import { undoManaged, useProcessActions } from "@/store/processActions";
import { useSystem } from "@/store/system";
import { HelpHint } from "@/ui/HelpHint";
import { Badge } from "@/ui/layout";

/** What homedeck has changed and can put back, and what it is still waiting on. */
export function ManagedStrip() {
  const t = useT();
  const managed = useSystem((state) => state.managed);
  const processes = useSystem((state) => state.processes);
  const closing = useProcessActions((state) => state.closing);
  const waiting = Object.values(closing);
  const changed = managed.filter((entry) => entry.suspended || entry.lowered);
  if (changed.length === 0 && waiting.length === 0) return null;

  const nameOf = (pid: number, startedAtMs: number) =>
    processes.find((process) => process.pid === pid && process.started_at_ms === startedAtMs)
      ?.name ?? t("system.unknown");

  return (
    <section
      aria-label={t("system.managed.title")}
      className="flex flex-col gap-1.5 rounded-[var(--radius-sm)] border border-accent-line bg-accent-soft px-3 py-2"
    >
      {changed.length > 0 && (
        <>
          <p className="eyebrow flex items-center gap-1.5">
            {t("system.managed.title")}
            <HelpHint topic="system.managed" about={t("system.managed.title")} />
          </p>
          <ul className="flex max-h-28 flex-col gap-1 overflow-auto">
            {changed.map((entry) => {
              const name = nameOf(entry.pid, entry.started_at_ms);
              return (
                <li
                  key={processKey(entry.pid, entry.started_at_ms)}
                  data-testid="managed-row"
                  className="flex items-center gap-2 text-[length:var(--text-sm)]"
                >
                  <span className="min-w-0 truncate font-medium">{name}</span>
                  <span className="num text-[length:var(--text-2xs)] text-fg-3">
                    PID {entry.pid}
                  </span>
                  {entry.suspended && <Badge tone="warning">{t("system.managed.suspended")}</Badge>}
                  {entry.lowered && <Badge tone="accent">{t("system.managed.lowered")}</Badge>}
                  <button
                    type="button"
                    className="btn btn-sm ml-auto"
                    aria-label={t("system.managed.undoFor", { name, pid: entry.pid })}
                    onClick={() => void undoManaged(entry, name)}
                  >
                    <Undo2 className="size-3" aria-hidden />
                    {t("system.managed.undo")}
                  </button>
                </li>
              );
            })}
          </ul>
        </>
      )}
      {waiting.map((target) => (
        <p
          key={processKey(target.pid, target.startedAtMs)}
          role="status"
          className="flex items-center gap-2 text-[length:var(--text-xs)] text-fg-2"
        >
          <Loader2 className="spin size-3 text-accent" aria-hidden />
          {t("system.managed.waiting", { name: target.name, pid: target.pid })}
        </p>
      ))}
    </section>
  );
}
