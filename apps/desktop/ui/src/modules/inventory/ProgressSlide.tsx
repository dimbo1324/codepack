import { Square, Timer } from "lucide-react";

import { useT } from "@/i18n/useT";
import { formatDuration } from "@/lib/format";
import { sectionTitle } from "@/lib/inventory";
import { cancelRun, useInventory } from "@/store/inventory";
import { EmptyState, Panel, ProgressBar, Stat, StatRow } from "@/ui/layout";

import { useNow } from "./useNow";

export function ProgressSlide() {
  const t = useT();
  const running = useInventory((state) => state.phase === "running");
  const cancelling = useInventory((state) => state.cancelling);
  const index = useInventory((state) => state.sectionIndex);
  const total = useInventory((state) => state.sectionTotal);
  const id = useInventory((state) => state.sectionId);
  const title = useInventory((state) => state.sectionTitle);
  const startedAt = useInventory((state) => state.runStartedAt);
  const now = useNow(running);

  if (!running) {
    return (
      <Panel>
        <EmptyState icon={Timer} title={t("inventory.progress.none")} />
      </Panel>
    );
  }

  const current =
    id !== null && title !== null ? sectionTitle(t, id, title) : t("inventory.progress.starting");

  return (
    <div className="flex flex-col gap-4" data-testid="inventory-progress">
      <StatRow>
        <Stat
          label={t("inventory.progress.section")}
          value={total > 0 ? `${index} / ${total}` : "–"}
          tone="accent"
        />
        <Stat label={t("inventory.progress.current")} value={current} />
        <Stat
          label={t("inventory.progress.elapsed")}
          value={formatDuration(startedAt === null ? 0 : now - startedAt)}
        />
      </StatRow>
      <ProgressBar
        value={total > 0 ? (Math.max(0, index - 1) / total) * 100 : null}
        label={t("inventory.progress.bar")}
      />
      <div>
        <button
          type="button"
          className="btn btn-danger btn-sm"
          disabled={cancelling}
          onClick={() => void cancelRun()}
        >
          <Square className="size-3" aria-hidden />
          {cancelling ? t("inventory.cancelling") : t("inventory.cancel")}
        </button>
      </div>
    </div>
  );
}
