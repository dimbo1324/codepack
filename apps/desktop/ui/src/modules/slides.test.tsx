import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";

import { openProjectAt, useSession } from "@/store/pack/session";
import { useSingleFile } from "@/store/pack/singleFileRun";
import { renderApp, resetStores } from "@/test/harness";

beforeEach(() => resetStores());

function activeSlide(id: string): HTMLElement {
  const slide = document.querySelector<HTMLElement>(`section[data-slide-id="${id}"]`);
  if (!slide) throw new Error(`slide ${id} is not mounted`);
  return slide;
}

async function openExport(options = {}, preferences = {}) {
  const rendered = await renderApp(options, { slideByModule: { pack: "export" }, ...preferences });
  await openProjectAt("C:\\code\\shop");
  await userEvent.click(screen.getByRole("button", { name: /^05 · Export/ }));
  await waitFor(() => expect(useSession.getState().saveDir).not.toBeNull());
  return rendered;
}

describe("export slide", () => {
  it("disables RAR with an install hint when no RAR tool is present", async () => {
    await openExport();
    const slide = activeSlide("export");
    expect(within(slide).getByRole("radio", { name: "RAR" })).toBeDisabled();
    expect(within(slide).getByTestId("rar-hint")).toHaveTextContent(/install WinRAR/);
    expect(within(slide).getByRole("radio", { name: "ZIP" })).toHaveAttribute(
      "aria-checked",
      "true",
    );
  });

  it("enables RAR when the backend found a tool", async () => {
    await openExport({ rarTool: "C:\\Program Files\\WinRAR\\Rar.exe" });
    const slide = activeSlide("export");
    const rar = within(slide).getByRole("radio", { name: "RAR" });
    expect(rar).toBeEnabled();
    await userEvent.click(rar);
    expect(rar).toHaveAttribute("aria-checked", "true");
    expect(useSession.getState().config?.archive_format).toBe("rar");
  });

  it("shows the Desktop as the default destination", async () => {
    await openExport();
    expect(within(activeSlide("export")).getByText("C:\\Users\\demo\\Desktop")).toBeInTheDocument();
  });

  it("writes a single file with progress and a result", async () => {
    const { mock } = await openExport({}, { exportMode: "single" });
    const slide = activeSlide("export");
    await waitFor(() =>
      expect(
        within(slide).getByText("C:\\Users\\demo\\Desktop\\shop_source.md"),
      ).toBeInTheDocument(),
    );
    await userEvent.click(within(slide).getByRole("radio", { name: "Absolute" }));
    await userEvent.click(within(slide).getByRole("button", { name: "Write the file" }));
    expect(await within(slide).findByTestId("onefile-progress")).toBeInTheDocument();
    expect(
      await within(slide).findByTestId("onefile-result", {}, { timeout: 3000 }),
    ).toHaveTextContent("Single file written");
    const call = mock.calls.find((entry) => entry.command === "start_single_file_export");
    expect(call?.args).toMatchObject({
      projectRoot: "C:\\code\\shop",
      outputPath: "C:\\Users\\demo\\Desktop\\shop_source.md",
    });
    expect(call?.args.options).toEqual({
      format: "md",
      path_style: "absolute",
      safety_mode: "balanced",
      include_tree: false,
      split_max_tokens: null,
      scope: "all",
      file_overrides: {},
    });
  });

  it("cancels a single-file run", async () => {
    const { mock } = await openExport({ tickMs: 30 }, { exportMode: "single" });
    const slide = activeSlide("export");
    await waitFor(() => expect(useSingleFile.getState().target).not.toBeNull());
    await userEvent.click(within(slide).getByRole("button", { name: "Write the file" }));
    await userEvent.click(await within(slide).findByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(useSingleFile.getState().result?.cancelled).toBe(true), {
      timeout: 3000,
    });
    expect(mock.calls.some((entry) => entry.command === "cancel_single_file_export")).toBe(true);
    expect(within(slide).getByTestId("onefile-result")).toHaveTextContent("Single file cancelled");
  });
});

describe("system module", () => {
  it("filters ports to listening sockets and jumps from a port to its process", async () => {
    await renderApp({}, { activeModule: "system", slideByModule: { system: "ports" } });
    const slide = activeSlide("ports");
    const count = await within(slide).findByTestId("port-count");
    await waitFor(() => expect(count).toHaveTextContent("900 of 900"));

    await userEvent.click(within(slide).getByRole("switch", { name: "Listening only" }));
    const [shown] = (count.textContent ?? "").split(" of ");
    expect(Number(shown?.replace(/\D/g, ""))).toBeGreaterThan(0);
    expect(Number(shown?.replace(/\D/g, ""))).toBeLessThan(900);
    for (const row of within(slide).getAllByTestId("port-row")) {
      const state = row.children[3]?.textContent;
      expect(state === "LISTEN" || state === "—").toBe(true);
    }

    const link = within(slide).getAllByTitle(/^Show process/)[0];
    if (!link) throw new Error("no process link rendered");
    await userEvent.click(link);
    expect(screen.getByTestId("dock-position")).toHaveTextContent("02");
    expect(
      await within(activeSlide("processes")).findByRole("button", { name: /Showing PID/ }),
    ).toBeInTheDocument();
  });

  it("lists processes sorted by memory and searches them", async () => {
    await renderApp({}, { activeModule: "system", slideByModule: { system: "processes" } });
    const slide = activeSlide("processes");
    await waitFor(() =>
      expect(within(slide).getByTestId("process-count")).toHaveTextContent("1,800 of 1,800"),
    );
    await userEvent.type(within(slide).getByRole("searchbox"), "postgres");
    expect(within(slide).getByTestId("process-count")).toHaveTextContent("120 of 1,800");
  });
});
