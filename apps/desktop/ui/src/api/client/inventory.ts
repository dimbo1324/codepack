import type {
  InventoryFinishedEvent,
  InventoryOptions,
  InventoryPlan,
  InventoryProgressEvent,
} from "../types";
import { call, on } from "./core";

export const inventoryPlan = (): Promise<InventoryPlan> => call("inventory_plan");
export const startInventory = (options: InventoryOptions): Promise<string> =>
  call("start_inventory", { options });
export const cancelInventory = (runId: string): Promise<void> =>
  call("cancel_inventory", { runId });
export const onInventoryProgress = (handler: (event: InventoryProgressEvent) => void) =>
  on("inventory:progress", handler);
export const onInventoryFinished = (handler: (event: InventoryFinishedEvent) => void) =>
  on("inventory:finished", handler);
