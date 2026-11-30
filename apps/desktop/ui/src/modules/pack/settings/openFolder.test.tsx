import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";

import { useSession } from "@/store/pack/session";
import { callsOf, renderApp, resetStores, slideElement } from "@/test/harness";

beforeEach(() => resetStores());

async function openSettings() {
  const rendered = await renderApp({}, { slideByModule: { pack: "settings" } });
  await waitFor(() => expect(useSession.getState().config).not.toBeNull());
  const slide = slideElement("settings");
  return { ...rendered, toggle: within(slide).getByRole("switch", { name: /open the folder/i }) };
}

describe("open the folder after saving", () => {
  it("is on by default", async () => {
    const { toggle } = await openSettings();

    expect(toggle).toHaveAttribute("aria-checked", "true");
    expect(useSession.getState().config?.open_folder_after_save).toBe(true);
  });

  it("turns off, stays off in the session, and is saved with the other defaults", async () => {
    const { mock, toggle } = await openSettings();

    await userEvent.click(toggle);

    expect(toggle).toHaveAttribute("aria-checked", "false");
    expect(useSession.getState().config?.open_folder_after_save).toBe(false);

    await userEvent.click(screen.getByRole("button", { name: /save as my defaults/i }));
    await waitFor(() => expect(callsOf(mock, "save_global_settings")).toHaveLength(1));
    const saved = callsOf(mock, "save_global_settings")[0];
    expect(JSON.stringify(saved?.args)).toContain('"open_folder_after_save":false');
  });
});
