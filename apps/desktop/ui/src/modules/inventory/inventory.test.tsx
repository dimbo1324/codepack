import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { INVENTORY_PLAN } from "@/api/mock/fixtures";
import { en } from "@/i18n/en";
import { inventoryEn } from "@/i18n/en/inventory";
import { inventorySectionsEn } from "@/i18n/en/inventorySections";
import { inventoryRu } from "@/i18n/ru/inventory";
import { inventorySectionsRu } from "@/i18n/ru/inventorySections";
import { slideTopicId } from "@/i18n/help/topics";
import { chosenSectionIds, folderLabel } from "@/lib/inventory";
import {
  answerQuestion,
  loadInventoryPlan,
  startFlow,
  toggleGroup,
  useInventory,
} from "@/store/inventory";
import { callsOf, installMock, renderApp, resetStores, slideElement } from "@/test/harness";

beforeEach(() => resetStores());
afterEach(() => vi.useRealTimers());

const startCalls = (mock: ReturnType<typeof installMock>) => callsOf(mock, "start_inventory");
const startOptions = (mock: ReturnType<typeof installMock>) =>
  (startCalls(mock)[0]?.args as { options: Record<string, unknown> }).options;

describe("the questions and their countdown", () => {
  async function ready() {
    vi.useFakeTimers();
    const mock = installMock({ tickMs: 5 });
    await loadInventoryPlan();
    expect(useInventory.getState().plan).not.toBeNull();
    return mock;
  }

  it("takes the default answer, yes, when a minute passes without one", async () => {
    const mock = await ready();
    startFlow();
    const { questionIndex, deadline } = useInventory.getState();
    expect(questionIndex).toBe(0);
    expect(deadline).toBe(Date.now() + 60_000);

    await vi.advanceTimersByTimeAsync(59_999);
    expect(useInventory.getState().answers).toEqual({});
    await vi.advanceTimersByTimeAsync(1);
    expect(useInventory.getState().answers).toEqual({ continue_without_admin: true });
    expect(useInventory.getState().questionIndex).toBe(1);
    expect(startCalls(mock)).toHaveLength(0);

    await vi.advanceTimersByTimeAsync(60_000);
    expect(useInventory.getState().answers).toEqual({
      continue_without_admin: true,
      include_secrets: true,
    });
    expect(startOptions(mock)).toMatchObject({
      continue_without_admin: true,
      include_secrets: true,
    });
  });

  it("proceeds at once on an early answer and stops the old clock", async () => {
    const mock = await ready();
    startFlow();
    answerQuestion(true);
    expect(useInventory.getState().questionIndex).toBe(1);
    await vi.advanceTimersByTimeAsync(30_000);
    answerQuestion(false);
    expect(useInventory.getState().phase).toBe("running");
    await vi.advanceTimersByTimeAsync(120_000);
    expect(startCalls(mock)).toHaveLength(1);
    expect(startOptions(mock)).toMatchObject({ include_secrets: false });
  });

  it("does not start anything when the person will not go on without administrator rights", async () => {
    const mock = await ready();
    startFlow();
    answerQuestion(false);
    expect(useInventory.getState()).toMatchObject({ phase: "setup", declined: true });
    await vi.advanceTimersByTimeAsync(180_000);
    expect(startCalls(mock)).toHaveLength(0);
  });

  it("asks for nothing until at least one group is chosen", async () => {
    await ready();
    useInventory.setState({ groups: [] });
    startFlow();
    expect(useInventory.getState().phase).toBe("setup");
  });
});

describe("choosing sections", () => {
  const plan = INVENTORY_PLAN;

  it("asks for every section when every group is chosen and for the chosen ones otherwise", () => {
    const all = new Set(plan.sections.map((s) => s.group));
    expect(chosenSectionIds(plan, all)).toEqual([]);
    const some = new Set(["hardware" as const]);
    expect(chosenSectionIds(plan, some)).toEqual(["cpu"]);
  });

  it("sends only the chosen groups' sections from the screen", async () => {
    const mock = installMock({ tickMs: 5 });
    await loadInventoryPlan();
    for (const group of useInventory.getState().groups) {
      if (group !== "hardware") toggleGroup(group);
    }
    startFlow();
    answerQuestion(true);
    answerQuestion(true);
    await waitFor(() => expect(startCalls(mock)).toHaveLength(1));
    expect(startOptions(mock)).toMatchObject({ sections: ["cpu"] });
  });

  it("strips a verbatim prefix from a folder", () => {
    expect(folderLabel("\\\\?\\C:\\Users\\a")).toBe("C:\\Users\\a");
    expect(folderLabel("C:\\Users\\a")).toBe("C:\\Users\\a");
  });
});

async function open(
  slide: string,
  options: Parameters<typeof renderApp>[0] = {},
  language: "en" | "ru" = "en",
) {
  return renderApp(options, {
    activeModule: "inventory",
    slideByModule: { inventory: slide },
    language,
  });
}

const press = (name: string) => userEvent.click(screen.getByRole("button", { name }));

describe("the screen, start to result", () => {
  it("walks through questions and progress to the result, and shows the folder", async () => {
    vi.useFakeTimers({ toFake: ["Date"] });
    const { mock } = await open("start", { tickMs: 100 });
    const start = slideElement("start");
    await within(start).findByRole("checkbox", { name: /System/ });
    await press("Start");

    const question = await screen.findByTestId("inventory-question");
    expect(question).toHaveTextContent("Not running as administrator: 2 sections will be skipped");
    expect(screen.getByTestId("inventory-countdown")).toHaveTextContent("Default Yes in 60 s");
    await userEvent.click(within(question).getByRole("button", { name: "Yes" }));
    expect(await screen.findByText("Include secrets?")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Yes" }));

    const progress = await screen.findByTestId("inventory-progress");
    expect(progress).toHaveTextContent(/\d+ \/ 11/);
    expect(within(progress).getByRole("button", { name: "Cancel" })).toBeEnabled();

    const result = await screen.findByTestId("inventory-result", {}, { timeout: 15_000 });
    expect(result).toHaveTextContent("Done");
    expect(result).toHaveTextContent("Skipped");
    const folder = within(result).getByTestId("inventory-folder").textContent ?? "";
    expect(folder).toContain("homedeck-inventory_ORBIT-PC");
    expect(folder.startsWith("\\\\?\\")).toBe(false);
    expect(within(result).getByText("Contains secrets")).toBeInTheDocument();

    await userEvent.click(within(result).getByRole("button", { name: "Open folder" }));
    expect(mock.revealed).toEqual([folder]);
  }, 40_000);

  it("shows no secrets warning when the secrets were left out", async () => {
    await open("start", { tickMs: 5 });
    await within(slideElement("start")).findByRole("checkbox", { name: /System/ });
    await press("Start");
    await screen.findByTestId("inventory-question");
    await press("Yes");
    await screen.findByText("Include secrets?");
    await press("No");
    const result = await screen.findByTestId("inventory-result", {}, { timeout: 15_000 });
    expect(within(result).queryByText("Contains secrets")).toBeNull();
  });

  it("cancels a run in progress and says it stopped early", async () => {
    const { mock } = await open("start", { tickMs: 150 });
    await within(slideElement("start")).findByRole("checkbox", { name: /System/ });
    await press("Start");
    await screen.findByTestId("inventory-question");
    await press("Yes");
    await screen.findByText("Include secrets?");
    await press("Yes");
    const progress = await screen.findByTestId("inventory-progress");
    await userEvent.click(within(progress).getByRole("button", { name: "Cancel" }));
    expect(callsOf(mock, "cancel_inventory")).toHaveLength(1);
    const result = await screen.findByTestId("inventory-result", {}, { timeout: 15_000 });
    expect(result).toHaveTextContent("Stopped early");
  });

  it("shows the empty states when nothing has been run", async () => {
    await open("questions");
    expect(await screen.findByText("No question is waiting.")).toBeInTheDocument();
  });

  it("puts a short hint on the not-administrator badge instead of a paragraph", async () => {
    await open("start");
    const start = slideElement("start");
    await within(start).findByText("Not administrator");
    expect(within(start).getByRole("button", { name: "Help: Not administrator" })).toBeVisible();
  });
});

describe("help", () => {
  it("has a topic for each slide, shown in the slide header", () => {
    for (const slide of ["start", "questions", "progress", "result"]) {
      expect(slideTopicId("inventory", slide)).toBe(`slide.inventory.${slide}`);
    }
  });
});

describe("Russian", () => {
  it("has a Russian string for every key, with no English words in the interface strings", () => {
    expect(Object.keys(inventoryRu).sort()).toEqual(Object.keys(inventoryEn).sort());
    expect(Object.keys(inventorySectionsRu).sort()).toEqual(
      Object.keys(inventorySectionsEn).sort(),
    );
    for (const [key, value] of Object.entries(inventoryRu)) {
      const words = value.replace(/\{\w+\}/g, "").match(/[A-Za-z]{2,}/g) ?? [];
      expect({ key, words }).toEqual({ key, words: [] });
    }
  });

  it("shows no English interface text on any slide of a finished run", async () => {
    await open("start", { tickMs: 5 }, "ru");
    const start = slideElement("start");
    await within(start).findByRole("checkbox", { name: /Система/ });
    await press("Запустить");
    await screen.findByTestId("inventory-question");
    await press("Да");
    await screen.findByText("Включить секреты?");
    await press("Да");
    const result = await screen.findByTestId("inventory-result", {}, { timeout: 15_000 });

    const english = Object.entries(inventoryEn)
      .filter(([key, value]) => !key.startsWith("module.") && /[A-Za-z]{3,}/.test(value))
      .map(([, value]) => value.replace(/\{\w+\}/g, "").trim())
      .filter((value) => value.length > 3 && !/^\W*$/.test(value));
    const folder = within(result).getByTestId("inventory-folder").textContent ?? "";
    const shown = [start, result]
      .map((element) => element.textContent ?? "")
      .join(" ")
      .replaceAll(folder, "")
      .replaceAll(INVENTORY_PLAN.default_destination ?? "", "");
    for (const value of english) expect(shown).not.toContain(value);
    for (const title of Object.values(INVENTORY_PLAN.sections).map((s) => s.title)) {
      expect(shown).not.toContain(title);
    }
    expect(result).toHaveTextContent("Пропущено");
    expect(result).toHaveTextContent("Резервная копия драйверов");
    expect(en["inventory.start"]).toBe("Start");
  });
});
