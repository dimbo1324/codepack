import { describe, expect, it } from "vitest";

import { createMockTransport } from ".";
import type { InventoryFinishedEvent, InventoryPlan, InventoryProgressEvent } from "../types";

async function run(options: Record<string, unknown>, cancelAfterMs: number | null = null) {
  const transport = createMockTransport({ tickMs: 5 });
  const progress: InventoryProgressEvent[] = [];
  const finished = new Promise<InventoryFinishedEvent>((resolve) => {
    void transport.listen<InventoryProgressEvent>("inventory:progress", (e) => progress.push(e));
    void transport.listen<InventoryFinishedEvent>("inventory:finished", resolve);
  });
  const runId = await transport.invoke<string>("start_inventory", { options });
  if (cancelAfterMs !== null) {
    setTimeout(() => void transport.invoke("cancel_inventory", { runId }), cancelAfterMs);
  }
  return { runId, progress, event: await finished };
}

describe("the inventory mock backend", () => {
  it("plans the two questions and marks what needs administrator rights", async () => {
    const plan = await createMockTransport().invoke<InventoryPlan>("inventory_plan");
    expect(plan.questions.map((q) => q.id)).toEqual(["continue_without_admin", "include_secrets"]);
    expect(plan.questions.every((q) => q.default_answer && q.timeout_secs === 60)).toBe(true);
    expect(plan.sections.some((s) => s.admin === "required")).toBe(true);
  });

  it("runs the chosen sections and finishes once with a folder path that has no verbatim prefix", async () => {
    const { runId, progress, event } = await run({
      sections: ["cpu", "git"],
      include_secrets: true,
    });
    expect(event.run_id).toBe(runId);
    expect(event.ok).toBe(true);
    expect(event.result?.sections.map((s) => s.id)).toEqual(["cpu", "git"]);
    expect(event.result?.folder.startsWith("\\\\?\\")).toBe(false);
    expect(progress.map((p) => p.phase)).toEqual(["started", "finished", "started", "finished"]);
  });

  it("keeps secret file names out of the result unless secrets were included", async () => {
    const without = await run({ sections: ["wifi"], include_secrets: false });
    const withSecrets = await run({ sections: ["wifi"], include_secrets: true });
    expect(without.event.result?.sections[0]?.secret_files).toEqual([]);
    expect(withSecrets.event.result?.sections[0]?.secret_files).toEqual([
      "SECRETS/wifi/passwords.txt",
    ]);
  });

  it("stops when cancelled and says so", async () => {
    const { event } = await run({}, 12);
    expect(event.cancelled).toBe(true);
    expect(event.result?.cancelled).toBe(true);
  });
});
