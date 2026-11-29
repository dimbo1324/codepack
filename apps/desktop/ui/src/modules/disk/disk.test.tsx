import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";

import type { MockOptions } from "@/api/mock";
import { diskReport } from "@/api/mock/fixtures";
import { categoryLabel, entryPath, groupReclaimable } from "@/lib/disk";
import { receiveDiskProgress, scanFolder, useDisk } from "@/store/disk";
import { useToasts } from "@/store/toasts";
import { callsOf, renderApp, resetStores, slideElement } from "@/test/harness";

beforeEach(() => resetStores());

async function open(slide: "volumes" | "scan" | "largest" | "reclaim", options: MockOptions = {}) {
  const rendered = await renderApp(
    { pickDirectory: () => "C:\\work", ...options },
    { activeModule: "disk", slideByModule: { disk: slide } },
  );
  return { ...rendered, slide: () => slideElement(slide) };
}

const finished = () => waitFor(() => expect(useDisk.getState().running).toBe(false));

describe("report shaping", () => {
  it("groups reclaimable folders by category, largest first, with totals", () => {
    const groups = groupReclaimable(diskReport("C:\\work").reclaimable);
    expect(groups.map((group) => group.category)).toEqual([
      "rust_target",
      "node_modules",
      "python_venv",
      "build_output",
    ]);
    const modules = groups[1];
    expect(modules?.bytes).toBe(4 * 1024 ** 3);
    expect(modules?.files).toBe(114_325);
    expect(modules?.items.map((item) => item.bytes)).toEqual([3 * 1024 ** 3, 1024 ** 3]);
  });

  it("shows an unknown category as the backend named it", () => {
    expect(categoryLabel((key) => key, "something_new")).toBe("something_new");
  });

  it("uses absolute entry paths as they are and joins relative ones to the root", () => {
    expect(entryPath("C:\\work", "D:\\other")).toBe("D:\\other");
    expect(entryPath("/home/me", "/var/x")).toBe("/var/x");
    expect(entryPath("C:\\work", "videos")).toBe("C:\\work\\videos");
    expect(entryPath("/home/me", "videos")).toBe("/home/me/videos");
  });
});

describe("volumes", () => {
  it("lists each volume with its usage and starts a scan of one", async () => {
    const { mock, slide } = await open("volumes");
    const volumes = await within(slide()).findAllByTestId("volume");
    expect(volumes).toHaveLength(2);
    expect(volumes[0]).toHaveTextContent("717.00 GB of 931.00 GB used");
    expect(volumes[0]).toHaveTextContent("214.00 GB free");

    await userEvent.click(
      within(volumes[0] as HTMLElement).getByRole("button", { name: "Scan this volume" }),
    );
    expect(screen.getByTestId("dock-position")).toHaveTextContent("02");
    expect(callsOf(mock, "start_disk_scan")[0]?.args).toEqual({ root: "C:\\" });
    await finished();
  });
});

describe("scanning", () => {
  it("shows progress, then the breakdown", async () => {
    const { slide } = await open("scan", { tickMs: 20 });
    await userEvent.click(
      within(slide()).getAllByRole("button", { name: "Choose a folder…" })[0] as HTMLElement,
    );
    const progress = await within(slide()).findByTestId("disk-progress");
    await waitFor(() => expect(progress).toHaveTextContent(/files seen/));
    await waitFor(() => expect(useDisk.getState().filesSeen).toBeGreaterThan(0));

    await waitFor(() => expect(within(slide()).getAllByTestId("disk-child")).toHaveLength(5), {
      timeout: 3000,
    });
    expect(within(slide()).queryByTestId("disk-progress")).not.toBeInTheDocument();
    expect(slide()).toHaveTextContent("48.00 GB");
    expect(slide()).toHaveTextContent("214,532");
  });

  it("can be cancelled while running", async () => {
    const { mock, slide } = await open("scan", { tickMs: 40 });
    await userEvent.click(
      within(slide()).getAllByRole("button", { name: "Choose a folder…" })[0] as HTMLElement,
    );
    await userEvent.click(await within(slide()).findByRole("button", { name: "Cancel" }));
    expect(callsOf(mock, "cancel_disk_scan")).toHaveLength(1);
    await waitFor(() => expect(useDisk.getState().cancelled).toBe(true), { timeout: 3000 });
    expect(useDisk.getState().running).toBe(false);
    expect(slide()).toHaveTextContent("Scan cancelled");
    expect(within(slide()).queryByTestId("disk-child")).not.toBeInTheDocument();
  });

  it("ignores events of another run", async () => {
    await open("scan", { tickMs: 200 });
    await act(async () => void scanFolder("C:\\work"));
    act(() => receiveDiskProgress({ run_id: "stranger", files_seen: 999 }));
    expect(useDisk.getState().filesSeen).not.toBe(999);
  });

  it("marks a partial report of a cancelled scan as incomplete", async () => {
    const { mock, slide } = await open("scan", {
      overrides: { start_disk_scan: () => "partial-run" },
    });
    await act(() => scanFolder("C:\\work"));
    act(() =>
      mock.emit("disk:finished", {
        run_id: "partial-run",
        ok: false,
        cancelled: true,
        error: null,
        report: diskReport("C:\\work"),
      }),
    );
    expect(slide()).toHaveTextContent("the figures below are incomplete");
  });

  it("reports a failed scan", async () => {
    await open("scan", {
      overrides: {
        start_disk_scan: () => {
          throw { message: "not a folder" };
        },
      },
    });
    await act(() => scanFolder("X:\\gone"));
    expect(useDisk.getState().running).toBe(false);
    expect(useToasts.getState().items[0]).toMatchObject({
      titleKey: "disk.scan.failed",
      detail: "not a folder",
    });
  });

  it("drills into a child folder and goes back without scanning again", async () => {
    const { mock, slide } = await open("scan");
    await act(() => scanFolder("C:\\work"));
    await finished();
    await userEvent.click(within(slide()).getByTitle("Scan into videos"));
    await finished();
    expect(callsOf(mock, "start_disk_scan").map((call) => call.args.root)).toEqual([
      "C:\\work",
      "C:\\work\\videos",
    ]);
    const trail = within(slide()).getByRole("navigation", { name: "Scanned folders" });
    expect(within(trail).getByRole("button", { name: "videos" })).toHaveAttribute(
      "aria-current",
      "location",
    );

    await userEvent.click(within(trail).getByRole("button", { name: "C:\\work" }));
    expect(useDisk.getState().trail).toHaveLength(1);
    expect(callsOf(mock, "start_disk_scan")).toHaveLength(2);
  });

  it("reveals an entry in the file manager and offers no way to delete", async () => {
    const { mock, slide } = await open("scan");
    await act(() => scanFolder("C:\\work"));
    await finished();
    await userEvent.click(
      within(slide()).getByRole("button", {
        name: "Show C:\\work\\videos in the file manager",
      }),
    );
    expect(mock.revealed).toEqual(["C:\\work\\videos"]);
    expect(within(slide()).queryByRole("button", { name: /delete|remove/i })).toBeNull();
  });
});

describe("report slides", () => {
  it("lists the largest files", async () => {
    const { slide } = await open("largest");
    await act(() => scanFolder("C:\\work"));
    await finished();
    const files = await within(slide()).findAllByTestId("disk-file");
    expect(files).toHaveLength(5);
    expect(files[0]).toHaveTextContent("demo-recording.mp4");
    expect(files[0]).toHaveTextContent("4.00 GB");
  });

  it("shows reclaimable folders grouped with totals", async () => {
    const { slide } = await open("reclaim");
    await act(() => scanFolder("C:\\work"));
    await finished();
    expect(
      await within(slide()).findByRole("heading", { name: "Node.js dependencies (node_modules)" }),
    ).toBeInTheDocument();
    expect(slide()).toHaveTextContent("4.00 GB in 114,325 files");
    expect(slide()).toHaveTextContent("15.12 GB");
  });
});
