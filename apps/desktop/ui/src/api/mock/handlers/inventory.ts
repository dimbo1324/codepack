import type { InventoryOptions } from "../../types";
import type { MockContext, MockHandlers } from "../context";
import { INVENTORY_PLAN, inventoryReport } from "../fixtures";

export function inventoryHandlers({ emit, tickMs }: MockContext): MockHandlers {
  let sequence = 0;
  const cancelled = new Set<string>();

  const start = (options: InventoryOptions): string => {
    const runId = `inventory-${++sequence}`;
    const ids = options.sections ?? [];
    const chosen = INVENTORY_PLAN.sections.filter((s) => ids.length === 0 || ids.includes(s.id));
    const parent = options.destination ?? INVENTORY_PLAN.default_destination ?? "C:\\Desktop";
    const folder = `${parent}\\homedeck-inventory_ORBIT-PC_2026-11-29_20-00-00`;
    let step = 0;
    const finish = (stoppedAt: number | null) => {
      emit("inventory:finished", {
        run_id: runId,
        ok: true,
        cancelled: stoppedAt !== null,
        error: null,
        result: inventoryReport(folder, options.include_secrets ?? false, ids, stoppedAt),
      });
    };
    const tick = () => {
      if (cancelled.has(runId)) return finish(step);
      if (step >= chosen.length) return finish(null);
      const section = chosen[step];
      if (!section) return finish(null);
      const common = {
        run_id: runId,
        index: step + 1,
        total: chosen.length,
        id: section.id,
        title: section.title,
      };
      emit("inventory:progress", { ...common, phase: "started", status: null });
      const status = !section.available
        ? "unavailable"
        : section.admin === "required"
          ? "skipped"
          : "ok";
      emit("inventory:progress", { ...common, phase: "finished", status });
      step += 1;
      setTimeout(tick, tickMs);
    };
    setTimeout(tick, tickMs);
    return runId;
  };

  return {
    inventory_plan: () => INVENTORY_PLAN,
    start_inventory: ({ options }) => start((options ?? {}) as InventoryOptions),
    cancel_inventory: ({ runId }) => {
      cancelled.add(runId as string);
    },
  };
}
