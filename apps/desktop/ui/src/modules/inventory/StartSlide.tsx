import { Play } from "lucide-react";
import { useEffect } from "react";

import { useT } from "@/i18n/useT";
import { availableGroups, groupLabel } from "@/lib/inventory";
import { useSlideActive } from "@/modules/slideContext";
import {
  chooseDestination,
  loadInventoryPlan,
  resetDestination,
  selectGroups,
  startFlow,
  toggleGroup,
  useInventory,
} from "@/store/inventory";
import { PathField } from "@/ui/controls";
import { HelpHint } from "@/ui/HelpHint";
import { Badge, Callout, Panel } from "@/ui/layout";

export function StartSlide() {
  const t = useT();
  const active = useSlideActive();
  const plan = useInventory((state) => state.plan);
  const planFailed = useInventory((state) => state.planFailed);
  const destination = useInventory((state) => state.destination);
  const groups = useInventory((state) => state.groups);
  const phase = useInventory((state) => state.phase);
  const declined = useInventory((state) => state.declined);

  useEffect(() => {
    if (active) void loadInventoryPlan();
  }, [active]);

  if (!plan) {
    return planFailed ? (
      <div className="flex items-center gap-3">
        <Callout tone="danger">{t("inventory.planFailed")}</Callout>
        <button type="button" className="btn btn-sm" onClick={() => void loadInventoryPlan()}>
          {t("common.refresh")}
        </button>
      </div>
    ) : (
      <p className="text-[length:var(--text-sm)] text-fg-3">{t("inventory.planLoading")}</p>
    );
  }

  const entries = availableGroups(plan);
  const busy = phase === "asking" || phase === "running";

  return (
    <div className="flex flex-col gap-4">
      <PathField
        label={t("inventory.destination")}
        help="inventory.destination"
        path={destination ?? plan.default_destination}
        placeholder={t("inventory.destination.placeholder")}
        changeLabel={t("common.change")}
        onChange={() => void chooseDestination()}
        resetLabel={destination === null ? undefined : t("inventory.destination.reset")}
        onReset={resetDestination}
        disabled={busy}
      />
      <Panel
        title={t("inventory.groups")}
        help="inventory.groups"
        actions={
          <>
            <button
              type="button"
              className="btn btn-ghost btn-sm"
              disabled={busy}
              onClick={() => selectGroups(true)}
            >
              {t("inventory.selectAll")}
            </button>
            <button
              type="button"
              className="btn btn-ghost btn-sm"
              disabled={busy}
              onClick={() => selectGroups(false)}
            >
              {t("inventory.selectNone")}
            </button>
          </>
        }
      >
        <ul className="grid grid-cols-[repeat(auto-fill,minmax(210px,1fr))] gap-x-4 gap-y-1.5">
          {entries.map(({ group, count }) => (
            <li key={group}>
              <label className="flex cursor-pointer items-center gap-2 text-[length:var(--text-sm)]">
                <input
                  type="checkbox"
                  checked={groups.includes(group)}
                  disabled={busy}
                  onChange={() => toggleGroup(group)}
                />
                <span className="min-w-0 flex-1 truncate">{groupLabel(t, group)}</span>
                <span className="num text-[length:var(--text-xs)] text-fg-3">{count}</span>
              </label>
            </li>
          ))}
        </ul>
      </Panel>
      <div className="flex flex-wrap items-center gap-3">
        <button
          type="button"
          className="btn btn-primary"
          disabled={busy || groups.length === 0}
          onClick={startFlow}
        >
          <Play className="size-3.5" aria-hidden />
          {t("inventory.start")}
        </button>
        {!plan.elevated && (
          <span className="flex items-center gap-1.5">
            <Badge tone="warning">{t("inventory.notAdmin")}</Badge>
            <HelpHint topic="inventory.admin" about={t("inventory.notAdmin")} />
          </span>
        )}
        {declined && (
          <span className="text-[length:var(--text-xs)] text-fg-3">{t("inventory.declined")}</span>
        )}
      </div>
    </div>
  );
}
