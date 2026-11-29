import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";

import type { MockOptions } from "@/api/mock";
import { historyRuns, OTHER_PROJECT, otherProjectRun } from "@/api/mock/fixtures";
import type { HistoryEntry } from "@/api/types";
import { changeRows, comparisonBlock, comparisonPair } from "@/lib/history";
import { callsOf, renderApp, resetStores, slideElement } from "@/test/harness";

beforeEach(() => resetStores());

const NOW = 1_790_000_000;
const [good, cancelled, failed, older] = historyRuns(NOW) as [
  HistoryEntry,
  HistoryEntry,
  HistoryEntry,
  HistoryEntry,
];
const foreign = otherProjectRun(NOW);

async function open(options: MockOptions = {}) {
  const rendered = await renderApp(options, { slideByModule: { pack: "history" } });
  const slide = () => slideElement("history");
  await waitFor(() => expect(within(slide()).getAllByTestId("history-row").length).toBe(5));
  return { ...rendered, slide };
}

const boxes = (slide: HTMLElement) => within(slide).getAllByRole("checkbox");
const compare = (slide: HTMLElement) =>
  within(slide).getByRole("button", { name: "Compare the two ticked runs" });

describe("comparison rules", () => {
  it("allows only two runs of one project that both recorded a snapshot", () => {
    expect(comparisonBlock(good, [])).toBeNull();
    expect(comparisonBlock(cancelled, [])).toBe("history.compare.noSnapshot");
    expect(comparisonBlock(failed, [good])).toBe("history.compare.noSnapshot");
    expect(comparisonBlock(foreign, [good])).toBe("history.compare.otherProject");
    expect(foreign.project_root).toBe(OTHER_PROJECT);
    expect(comparisonBlock(older, [good])).toBeNull();
    const third = { ...older, id: 1 };
    expect(comparisonBlock(third, [good, older])).toBe("history.compare.twoAlready");
    expect(comparisonBlock(good, [good, older])).toBeNull();
  });

  it("takes the older run as the base whichever was ticked first", () => {
    expect(comparisonPair([good])).toBeNull();
    expect(comparisonPair([good, older])).toEqual({ base: older, target: good });
    expect(comparisonPair([older, good])).toEqual({ base: older, target: good });
  });

  it("flattens a report into rows that keep both sizes of a modification", () => {
    const rows = changeRows({
      added: [{ path: "a", size_bytes: 1 }],
      removed: [{ path: "r", size_bytes: 2 }],
      modified: [{ path: "m", old_size_bytes: 3, new_size_bytes: 4 }],
      unchanged_count: 0,
    });
    expect(rows).toEqual([
      { kind: "added", path: "a", oldBytes: null, newBytes: 1 },
      { kind: "removed", path: "r", oldBytes: 2, newBytes: null },
      { kind: "modified", path: "m", oldBytes: 3, newBytes: 4 },
    ]);
  });
});

describe("history slide", () => {
  it("disables runs that cannot be compared, with the reason", async () => {
    const { slide } = await open();
    const [first, second, third, , other] = boxes(slide());
    expect(compare(slide())).toBeDisabled();
    expect(second).toBeDisabled();
    expect(second).toHaveAccessibleName(/recorded no snapshot/);
    expect(third).toBeDisabled();
    expect(other).toBeEnabled();

    await userEvent.click(first as HTMLElement);
    expect(other).toBeDisabled();
    expect(other).toHaveAccessibleName(/different project/);
    expect(compare(slide())).toBeDisabled();
  });

  it("compares two runs and shows what changed", async () => {
    const { mock, slide } = await open();
    const [newest, , , oldest] = boxes(slide());
    await userEvent.click(newest as HTMLElement);
    await userEvent.click(oldest as HTMLElement);
    expect(callsOf(mock, "compare_export_runs")).toEqual([]);
    await userEvent.click(compare(slide()));

    const view = await within(slide()).findByTestId("comparison");
    expect(callsOf(mock, "compare_export_runs")[0]?.args).toEqual({
      baseRunId: 37,
      targetRunId: 40,
    });
    await waitFor(() => expect(within(view).getAllByTestId("change-row")).toHaveLength(5));
    expect(view).toHaveTextContent("Unchanged");
    expect(view).toHaveTextContent("8.70 KB → 9.20 KB");

    await userEvent.click(within(view).getByRole("radio", { name: "Removed" }));
    expect(within(view).getAllByTestId("change-row")).toHaveLength(1);

    await userEvent.click(within(view).getByRole("button", { name: "Close the comparison" }));
    expect(within(slide()).queryByTestId("comparison")).not.toBeInTheDocument();
  });

  it("drops the comparison when the selection changes", async () => {
    const { slide } = await open();
    const [newest, , , oldest] = boxes(slide());
    await userEvent.click(newest as HTMLElement);
    await userEvent.click(oldest as HTMLElement);
    await userEvent.click(compare(slide()));
    await within(slide()).findByTestId("comparison");
    await userEvent.click(oldest as HTMLElement);
    expect(within(slide()).queryByTestId("comparison")).not.toBeInTheDocument();
    expect(compare(slide())).toBeDisabled();
  });

  it("says why a comparison failed", async () => {
    const { slide } = await open({
      overrides: {
        compare_export_runs: () => {
          throw { message: "snapshot pruned" };
        },
      },
    });
    const [newest, , , oldest] = boxes(slide());
    await userEvent.click(newest as HTMLElement);
    await userEvent.click(oldest as HTMLElement);
    await userEvent.click(compare(slide()));
    expect(await screen.findByRole("alert")).toHaveTextContent("snapshot pruned");
  });
});
