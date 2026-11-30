import { useId, useState } from "react";

import type { AutostartEntry } from "@/api/types";
import { useT } from "@/i18n/useT";
import { blockedLabel, blockedTopic, entryKey } from "@/lib/autostart";
import { cn } from "@/lib/cn";
import { switchAutostart, useAutostart } from "@/store/autostart";
import { ConfirmDialog } from "@/ui/Dialog";
import { HelpHint } from "@/ui/HelpHint";

/** The switch of one entry. Turning off asks first; turning on, or undoing, does not. */
export function EntryToggle({ entry }: { entry: AutostartEntry }) {
  const t = useT();
  const busy = useAutostart((state) => state.switching[entryKey(entry)] === true);
  const [asking, setAsking] = useState(false);
  const checked = entry.enabled === true;
  const reason = blockedLabel(t, entry.toggle_blocked);
  const label = t("autostart.toggle", { name: entry.name });
  const reasonId = useId();

  const press = () => {
    if (checked) setAsking(true);
    else void switchAutostart(entry, true);
  };

  return (
    <div className="flex shrink-0 flex-col items-end gap-0.5">
      <span className="flex items-center gap-1.5">
        <HelpHint topic={blockedTopic(entry.toggle_blocked)} about={t("autostart.toggle.about")} />
        <button
          type="button"
          role="switch"
          aria-checked={checked}
          aria-label={label}
          aria-describedby={entry.can_toggle ? undefined : reasonId}
          title={entry.can_toggle ? undefined : reason}
          disabled={!entry.can_toggle || busy}
          onClick={press}
          className={cn(
            "relative h-[18px] w-[32px] shrink-0 rounded-[var(--radius-xs)] border transition-colors disabled:opacity-55",
            checked ? "border-accent bg-accent" : "border-line-strong bg-surface-3",
          )}
        >
          <span
            className={cn(
              "absolute top-[2px] h-[12px] w-[12px] rounded-[2px] transition-[left,background-color]",
              checked ? "left-[16px] bg-on-accent" : "left-[2px] bg-fg-3",
            )}
          />
        </button>
      </span>
      {!entry.can_toggle && (
        <span
          id={reasonId}
          data-testid="autostart-blocked"
          className="text-[length:var(--text-2xs)] text-fg-3"
        >
          {reason}
        </span>
      )}
      {asking && (
        <ConfirmDialog
          title={t("autostart.confirm.title", { name: entry.name })}
          confirmLabel={t("autostart.confirm.disable")}
          cancelLabel={t("common.cancel")}
          onConfirm={() => {
            setAsking(false);
            void switchAutostart(entry, false);
          }}
          onCancel={() => setAsking(false)}
        >
          <p className="text-[length:var(--text-sm)]">{t("autostart.confirm.text")}</p>
        </ConfirmDialog>
      )}
    </div>
  );
}
