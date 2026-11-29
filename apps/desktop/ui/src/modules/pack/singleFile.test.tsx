import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { MockOptions } from "@/api/mock";
import type { SingleFileOptions, SingleFilePlan } from "@/api/types";
import { CONTEXT_WINDOW_32K, planRows, planStamp } from "@/lib/singleFile";
import { defaultConfig } from "@/api/mock/fixtures";
import { openProjectAt, updateConfig, useSession } from "@/store/pack/session";
import { buildSingleFilePlan, useSingleFilePlan } from "@/store/pack/singleFilePlan";
import { useSingleFile } from "@/store/pack/singleFileRun";
import { useToasts } from "@/store/toasts";
import { callsOf, renderApp, resetStores, slideElement } from "@/test/harness";

beforeEach(() => resetStores());

async function open(options: MockOptions = {}) {
  const rendered = await renderApp(options, {
    slideByModule: { pack: "export" },
    exportMode: "single",
  });
  await act(() => openProjectAt("C:\\code\\shop"));
  await userEvent.click(screen.getByRole("button", { name: /^05 · Export/ }));
  await waitFor(() => expect(useSingleFile.getState().target).not.toBeNull());
  return { ...rendered, slide: () => slideElement("export") };
}

async function preview(slide: HTMLElement) {
  await userEvent.click(within(slide).getByRole("button", { name: "Preview the plan" }));
  return within(slide).findByTestId("onefile-plan");
}

const options = (extra: Partial<SingleFileOptions> = {}): SingleFileOptions => ({
  format: "md",
  path_style: "relative",
  safety_mode: "balanced",
  include_tree: false,
  split_max_tokens: null,
  scope: "all",
  file_overrides: {},
  ...extra,
});

const planOf = (count: number): SingleFilePlan => ({
  files: Array.from({ length: count }, (_, index) => ({
    relative_path: `src/file-${String(index).padStart(5, "0")}.ts`,
    size_bytes: 400,
    tokens: 100,
  })),
  total_bytes: count * 400,
  estimated_tokens: count * 100,
  parts: 1,
  skipped_binary: 0,
  skipped_too_large: 0,
  skipped_unreadable: 0,
  excluded_by_plan: 0,
  warnings: [],
});

describe("plan rules", () => {
  it("changes the fingerprint for every option and ignores window-only settings", () => {
    const config = defaultConfig();
    const base = planStamp("/p", config, options());
    for (const change of [
      options({ format: "txt" }),
      options({ path_style: "absolute" }),
      options({ safety_mode: "safe" }),
      options({ include_tree: true }),
      options({ split_max_tokens: CONTEXT_WINDOW_32K }),
      options({ scope: "uncommitted" }),
      options({ file_overrides: { a: false } }),
    ]) {
      expect(planStamp("/p", config, change)).not.toBe(base);
    }
    expect(planStamp("/q", config, options())).not.toBe(base);
    expect(planStamp("/p", { ...config, max_text_file_mb: 9 }, options())).not.toBe(base);
    expect(planStamp("/p", { ...config, theme: "dark", language: "ru" }, options())).toBe(base);
    expect(planStamp("/p", config, options({ file_overrides: { b: false, a: false } }))).toBe(
      planStamp("/p", config, options({ file_overrides: { a: false, b: false } })),
    );
  });

  it("keeps an unticked file listed after a rebuilt plan drops it", () => {
    const [first, second] = planOf(2).files;
    if (!first || !second) throw new Error("two files");
    const known = new Map([[second.relative_path, second]]);
    const rows = planRows([first], known, { [second.relative_path]: false, "gone.ts": false });
    expect(rows.map((row) => [row.path, row.selected, row.tokens])).toEqual([
      ["gone.ts", false, null],
      [first.relative_path, true, 100],
      [second.relative_path, false, 100],
    ]);
  });
});

describe("options", () => {
  it("sends the tree, split and scope choices to the export", async () => {
    const { mock, slide } = await open();
    const panel = slide();
    await userEvent.click(within(panel).getByRole("switch", { name: /Include the file tree/ }));
    await userEvent.click(within(panel).getByRole("radio", { name: "32k" }));
    await userEvent.click(within(panel).getByRole("radio", { name: "Uncommitted" }));
    await userEvent.click(within(panel).getByRole("button", { name: "Write the file" }));
    await waitFor(() => expect(callsOf(mock, "start_single_file_export")).toHaveLength(1));
    expect(callsOf(mock, "start_single_file_export")[0]?.args.options).toEqual(
      options({
        include_tree: true,
        split_max_tokens: CONTEXT_WINDOW_32K,
        scope: "uncommitted",
      }),
    );
  });

  it("warns whenever secrets would be written", async () => {
    const { slide } = await open();
    expect(slide()).not.toHaveTextContent("writes secrets as they are");
    await userEvent.click(within(slide()).getByRole("radio", { name: "Full" }));
    expect(slide()).toHaveTextContent("Full safety writes secrets as they are");
  });

  it("lists every written part when the backend wrote several", async () => {
    const { mock, slide } = await open({
      overrides: { start_single_file_export: () => "split-run" },
    });
    await userEvent.click(within(slide()).getByRole("button", { name: "Write the file" }));
    act(() =>
      mock.emit("onefile:finished", {
        run_id: "split-run",
        ok: true,
        cancelled: false,
        error: null,
        output_path: "D:\\out\\a.part1.md",
        output_paths: ["D:\\out\\a.part1.md", "D:\\out\\a.part2.md"],
        files_written: 3,
        skipped_binary: 0,
        skipped_too_large: 0,
        skipped_unreadable: 0,
        excluded_by_plan: 0,
        redacted_substitutions: 0,
        output_bytes: 10,
        estimated_tokens: 3,
      }),
    );
    const result = within(slide()).getByTestId("onefile-result");
    expect(result).toHaveTextContent("Written in 2 parts");
    expect(result).toHaveTextContent("a.part1.md");
    expect(result).toHaveTextContent("a.part2.md");
  });
});

describe("destination", () => {
  it("is suggested again when the same project is reopened", async () => {
    await open();
    await act(() => openProjectAt("C:\\code\\shop"));
    await userEvent.click(screen.getByRole("button", { name: /^05 · Export/ }));
    await waitFor(() =>
      expect(useSingleFile.getState().target?.path).toBe(
        "C:\\Users\\demo\\Desktop\\shop_source.md",
      ),
    );
  });
});

describe("plan preview", () => {
  it("shows files, tokens, parts and warnings without writing anything", async () => {
    const { mock, slide } = await open();
    await userEvent.click(within(slide()).getByRole("radio", { name: "Full" }));
    const plan = await preview(slide());
    expect(within(plan).getAllByTestId("plan-row").length).toBeGreaterThan(10);
    expect(plan).toHaveTextContent("Parts");
    expect(plan).toHaveTextContent("secrets are written as they are");
    expect(callsOf(mock, "start_single_file_export")).toEqual([]);
  });

  it("turns checkboxes into file overrides and marks the plan stale until rebuilt", async () => {
    const { mock, slide } = await open();
    const plan = await preview(slide());
    const selection = () => within(plan).getByTestId("onefile-selection").textContent;
    const before = selection();

    const box = within(plan).getByRole("checkbox", { name: /README\.md/ });
    await userEvent.click(box);
    expect(useSingleFile.getState().overrides).toEqual({ "README.md": false });
    expect(selection()).not.toBe(before);
    expect(plan).toHaveTextContent("Options changed since this plan was built");

    await userEvent.click(within(plan).getByRole("button", { name: "Rebuild the plan" }));
    await waitFor(() =>
      expect(plan).not.toHaveTextContent("Options changed since this plan was built"),
    );
    expect(callsOf(mock, "plan_single_file").at(-1)?.args.options).toMatchObject({
      file_overrides: { "README.md": false },
    });
    const kept = within(plan).getByRole("checkbox", { name: /README\.md/ });
    expect(kept).not.toBeChecked();

    await userEvent.click(kept);
    expect(useSingleFile.getState().overrides).toEqual({});
  });

  it("goes stale when a setting changes on another slide", async () => {
    const { slide } = await open();
    const plan = await preview(slide());
    act(() => updateConfig({ max_text_file_mb: 7 }));
    expect(plan).toHaveTextContent("Options changed since this plan was built");
  });

  it("renders only a window of thousands of files", async () => {
    const { slide } = await open({ overrides: { plan_single_file: () => planOf(5_000) } });
    const plan = await preview(slide());
    expect(within(plan).getAllByTestId("plan-row").length).toBeLessThan(60);
    expect(plan).toHaveTextContent("Ticked: 5,000 files");
    await userEvent.type(within(plan).getByRole("searchbox"), "file-04999");
    expect(within(plan).getAllByTestId("plan-row")).toHaveLength(1);
  });

  it("drops a reply that a newer request or another project has overtaken", async () => {
    const replies: Array<(plan: SingleFilePlan) => void> = [];
    await open({
      overrides: {
        plan_single_file: () =>
          new Promise<SingleFilePlan>((resolve) => {
            replies.push(resolve);
          }),
      },
    });
    const first = buildSingleFilePlan();
    const second = buildSingleFilePlan();
    replies[1]?.(planOf(2));
    replies[0]?.(planOf(1));
    await act(() => Promise.all([first, second]));
    expect(useSingleFilePlan.getState().plan?.files).toHaveLength(2);

    const third = buildSingleFilePlan();
    await act(() => openProjectAt("C:\\code\\other"));
    replies[2]?.(planOf(3));
    await act(() => third);
    expect(useSingleFilePlan.getState().plan).toBeNull();
    expect(useSingleFilePlan.getState().loading).toBe(false);
  });

  it("forgets overrides and the plan when another project opens", async () => {
    const { slide } = await open();
    const plan = await preview(slide());
    await userEvent.click(within(plan).getByRole("checkbox", { name: /README\.md/ }));
    await act(() => openProjectAt("C:\\code\\other"));
    expect(useSingleFile.getState().overrides).toEqual({});
    expect(useSingleFilePlan.getState().plan).toBeNull();
    expect(useSession.getState().project?.root).toBe("C:\\code\\other");
  });
});

describe("clipboard", () => {
  const stubClipboard = (writeText: (text: string) => Promise<void>) =>
    vi.spyOn(navigator.clipboard, "writeText").mockImplementation(writeText);

  it("copies what the backend rendered with the options on screen", async () => {
    const { mock, slide } = await open({
      overrides: {
        copy_single_file: () => ({ text: "# shop", bytes: 6, estimated_tokens: 2 }),
      },
    });
    const user = userEvent.setup();
    const write = stubClipboard(async () => undefined);
    await user.click(within(slide()).getByRole("button", { name: "Copy to clipboard" }));
    await waitFor(() => expect(write).toHaveBeenCalledWith("# shop"));
    expect(callsOf(mock, "copy_single_file")[0]?.args).toMatchObject({
      projectRoot: "C:\\code\\shop",
      options: options(),
    });
    expect(callsOf(mock, "start_single_file_export")).toEqual([]);
    write.mockRestore();
  });

  it("offers a second click when the clipboard refuses", async () => {
    const { mock, slide } = await open();
    const user = userEvent.setup();
    let allowed = false;
    const write = stubClipboard(async () => {
      if (!allowed) throw new Error("denied");
    });
    await user.click(within(slide()).getByRole("button", { name: "Copy to clipboard" }));
    const retry = await within(slide()).findByRole("button", { name: "Copy now" });
    allowed = true;
    await user.click(retry);
    await waitFor(() =>
      expect(within(slide()).queryByRole("button", { name: "Copy now" })).toBeNull(),
    );
    expect(callsOf(mock, "copy_single_file")).toHaveLength(1);
    write.mockRestore();
  });

  it("reports a result too large for the clipboard", async () => {
    const { slide } = await open({
      overrides: {
        copy_single_file: () => {
          throw { message: "too large for the clipboard" };
        },
      },
    });
    await userEvent.click(within(slide()).getByRole("button", { name: "Copy to clipboard" }));
    await waitFor(() =>
      expect(useToasts.getState().items.at(-1)).toMatchObject({
        titleKey: "onefile.copy.failed",
        detail: "too large for the clipboard",
      }),
    );
    expect(useSingleFilePlan.getState().copying).toBe(false);
  });
});
