import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { MockOptions } from "@/api/mock";
import { CLOSE_WAIT_MS, resetProcessActions } from "@/store/processActions";
import { AUTO_REFRESH_SECONDS, refreshSystem, useSystem } from "@/store/system";
import { callsOf, renderApp, resetStores, slideElement } from "@/test/harness";

beforeEach(() => resetStores());

const CHANGING = ["process_action", "kill_process_tree"];

async function open(slide: "overview" | "processes" | "ports", options: MockOptions = {}) {
  const rendered = await renderApp(options, {
    activeModule: "system",
    slideByModule: { system: slide },
  });
  await waitFor(() => expect(useSystem.getState().loaded).toBe(true));
  return { ...rendered, slide: () => slideElement(slide) };
}

async function openProcess(pid: number, options: MockOptions = {}) {
  const rendered = await open("processes", options);
  await userEvent.type(within(rendered.slide()).getByRole("searchbox"), String(pid));
  return rendered;
}

const trigger = (scope: HTMLElement, pid: number) =>
  within(scope).getByRole("button", {
    name: new RegExp(`^Actions for .*\\(PID ${pid}\\)|\\(PID ${pid}\\) is protected`),
  });

async function openMenu(scope: HTMLElement, pid: number) {
  await userEvent.click(trigger(scope, pid));
  return screen.getByRole("menu");
}

const choose = (menu: HTMLElement, name: string) =>
  userEvent.click(within(menu).getByRole("menuitem", { name }));

describe("process action menu", () => {
  it("lists the actions from safe to destructive", async () => {
    const { slide } = await openProcess(112);
    const menu = await openMenu(slide(), 112);
    expect(
      within(menu)
        .getAllByRole("menuitem")
        .map((item) => item.textContent),
    ).toEqual([
      "Lower priority",
      "Suspend",
      "Ask to close",
      "Force kill",
      "Kill with child processes",
    ]);
  });

  it("asks before killing, naming the process, PID, path and the risk", async () => {
    const { mock, slide } = await openProcess(112);
    await choose(await openMenu(slide(), 112), "Force kill");

    const dialog = screen.getByRole("alertdialog", { name: "Force kill chrome.exe?" });
    expect(dialog).toHaveTextContent("chrome.exe");
    expect(dialog).toHaveTextContent("112");
    expect(dialog).toHaveTextContent("C:\\Program Files\\chrome\\chrome.exe");
    expect(dialog).toHaveTextContent("Unsaved data in this process may be lost.");
    expect(within(dialog).getByRole("button", { name: "Cancel" })).toHaveFocus();
    expect(callsOf(mock, ...CHANGING)).toEqual([]);

    await userEvent.click(within(dialog).getByRole("button", { name: "Force kill" }));
    await waitFor(() => expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument());
    expect(callsOf(mock, "process_action")[0]?.args).toMatchObject({ pid: 112, action: "kill" });
    await waitFor(() =>
      expect(within(slide()).getByTestId("process-count")).toHaveTextContent("0 of 1,799"),
    );
  });

  it.each([
    ["Suspend", "Suspend chrome.exe?"],
    ["Ask to close", "Ask chrome.exe to close?"],
    ["Kill with child processes", "Kill chrome.exe and its child processes?"],
    ["Lower priority", "Lower the priority of chrome.exe?"],
  ])("makes no call for %s when its dialog is cancelled", async (item, title) => {
    const { mock, slide } = await openProcess(112);
    await choose(await openMenu(slide(), 112), item);
    const dialog = screen.getByRole("alertdialog", { name: title });
    await userEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(callsOf(mock, ...CHANGING)).toEqual([]);
  });

  it("keeps focus inside the dialog, cancels with Escape and gives focus back", async () => {
    const { mock, slide } = await openProcess(112);
    await choose(await openMenu(slide(), 112), "Force kill");
    const dialog = screen.getByRole("alertdialog");
    const cancel = within(dialog).getByRole("button", { name: "Cancel" });
    const confirm = within(dialog).getByRole("button", { name: "Force kill" });

    await userEvent.tab();
    expect(confirm).toHaveFocus();
    await userEvent.tab();
    expect(cancel).toHaveFocus();
    await userEvent.tab({ shift: true });
    expect(confirm).toHaveFocus();

    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(trigger(slide(), 112)).toHaveFocus();
    expect(callsOf(mock, ...CHANGING)).toEqual([]);
  });

  it("still answers Escape and Tab when focus has slipped out of the dialog", async () => {
    const { mock, slide } = await openProcess(112);
    await choose(await openMenu(slide(), 112), "Force kill");
    await userEvent.click(screen.getByTestId("dialog-scrim"));
    const dialog = screen.getByRole("alertdialog");
    expect(within(dialog).getByRole("button", { name: "Cancel" })).toHaveFocus();

    act(() => (document.activeElement as HTMLElement).blur());
    await userEvent.tab();
    expect(dialog.contains(document.activeElement)).toBe(true);
    act(() => (document.activeElement as HTMLElement).blur());
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(callsOf(mock, ...CHANGING)).toEqual([]);
  });

  it("moves through the menu with the arrows without moving the carousel", async () => {
    const { slide } = await openProcess(112);
    await openMenu(slide(), 112);
    const item = (name: string) => screen.getByRole("menuitem", { name });
    expect(item("Lower priority")).toHaveFocus();

    await userEvent.keyboard("{ArrowDown}");
    expect(item("Suspend")).toHaveFocus();
    await userEvent.keyboard("{ArrowUp}{ArrowUp}");
    expect(item("Kill with child processes")).toHaveFocus();
    await userEvent.keyboard("{ArrowRight}{ArrowLeft}{ArrowLeft}");
    expect(screen.getByTestId("dock-position")).toHaveTextContent("02");

    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("menu")).not.toBeInTheDocument();
    expect(trigger(slide(), 112)).toHaveFocus();
  });

  it("ignores workspace shortcuts while a dialog is open", async () => {
    const { slide } = await openProcess(112);
    await choose(await openMenu(slide(), 112), "Force kill");
    fireEvent.keyDown(window, { key: "3", code: "Digit3" });
    fireEvent.keyDown(window, { key: "1", code: "Digit1", altKey: true });
    fireEvent.keyDown(window, { key: "m", code: "KeyM" });
    fireEvent.keyDown(window, { key: "ArrowRight", code: "ArrowRight" });
    expect(screen.getByTestId("dock-position")).toHaveTextContent("02");
    expect(document.documentElement.dataset.module).toBe("system");
    expect(screen.queryByRole("dialog", { name: "Map" })).not.toBeInTheDocument();
  });

  it("shows a lock and the reason for a protected process, with every action disabled", async () => {
    const { mock, slide } = await openProcess(108);
    expect(trigger(slide(), 108)).toHaveAccessibleName(
      /homedeck-desktop\.exe \(PID 108\) is protected\. Part of homedeck/,
    );
    const menu = await openMenu(slide(), 108);
    expect(menu.parentElement).toHaveTextContent("homedeck never acts on itself");
    const items = within(menu).getAllByRole("menuitem");
    expect(items).toHaveLength(5);
    for (const item of items) {
      expect(item).toHaveAttribute("aria-disabled", "true");
      await userEvent.click(item);
    }
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(callsOf(mock, ...CHANGING)).toEqual([]);
  });

  it("explains a refusal with the text for its code, in the chosen language", async () => {
    const { slide } = await openProcess(112, {
      overrides: {
        process_action: () => {
          throw { code: "access_denied", message: "denied" };
        },
      },
    });
    await userEvent.click(screen.getByRole("button", { name: "Switch to Russian" }));
    await userEvent.click(within(slide()).getByRole("button", { name: /Действия.*PID 112/ }));
    await choose(screen.getByRole("menu"), "Приостановить");
    await userEvent.click(
      within(screen.getByRole("alertdialog")).getByRole("button", { name: "Приостановить" }),
    );
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Операционная система отказала: нет доступа.",
    );
  });
});

describe("escalation", () => {
  it("offers force kill when the process is still running after being asked", async () => {
    const { mock, slide } = await openProcess(116);
    await choose(await openMenu(slide(), 116), "Ask to close");
    vi.useFakeTimers();
    try {
      fireEvent.click(
        within(screen.getByRole("alertdialog")).getByRole("button", { name: "Ask to close" }),
      );
      await act(() => vi.advanceTimersByTimeAsync(CLOSE_WAIT_MS / 2));
      expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
      expect(screen.getByText(/Waiting for code\.exe \(PID 116\) to close/)).toBeInTheDocument();

      await act(() => vi.advanceTimersByTimeAsync(CLOSE_WAIT_MS));
      const dialog = screen.getByRole("alertdialog", { name: "Force kill code.exe?" });
      expect(dialog).toHaveTextContent("is still running after being asked to close");
      expect(dialog).toHaveTextContent("Unsaved data in this process may be lost.");
      expect(callsOf(mock, "process_action")).toHaveLength(1);

      fireEvent.click(within(dialog).getByRole("button", { name: "Force kill" }));
      await act(() => vi.advanceTimersByTimeAsync(100));
      expect(callsOf(mock, "process_action").at(-1)?.args.action).toBe("kill");
    } finally {
      resetProcessActions();
      vi.useRealTimers();
    }
  });
});

describe("changed by homedeck", () => {
  it("lists a suspended process and undoes it with one click", async () => {
    const { mock, slide } = await openProcess(112);
    expect(within(slide()).queryByTestId("managed-row")).not.toBeInTheDocument();
    await choose(await openMenu(slide(), 112), "Suspend");
    await userEvent.click(
      within(screen.getByRole("alertdialog")).getByRole("button", { name: "Suspend" }),
    );

    const row = await within(slide()).findByTestId("managed-row");
    expect(row).toHaveTextContent("chrome.exe");
    expect(row).toHaveTextContent("Suspended");
    expect(await openMenu(slide(), 112)).toHaveTextContent("Resume");
    await userEvent.keyboard("{Escape}");

    await userEvent.click(
      within(row).getByRole("button", { name: "Undo the changes to chrome.exe (PID 112)" }),
    );
    await waitFor(() =>
      expect(within(slide()).queryByTestId("managed-row")).not.toBeInTheDocument(),
    );
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(callsOf(mock, "process_action").map((call) => call.args.action)).toEqual([
      "suspend",
      "resume",
    ]);
  });
});

describe("refreshing", () => {
  it("pauses auto-refresh while a menu is open and resumes after", async () => {
    const { mock, slide } = await openProcess(112);
    await userEvent.click(within(slide()).getByRole("switch", { name: /Auto-refresh every/ }));
    await act(() => refreshSystem());
    vi.useFakeTimers();
    try {
      // Restarts the interval under the fake clock.
      const auto = within(slide()).getByRole("switch", { name: /Auto-refresh every/ });
      fireEvent.click(auto);
      fireEvent.click(auto);
      const period = AUTO_REFRESH_SECONDS * 1000;
      const snapshots = () => callsOf(mock, "system_snapshot").length;

      fireEvent.click(trigger(slide(), 112));
      const held = snapshots();
      await act(() => vi.advanceTimersByTimeAsync(period * 3));
      expect(snapshots()).toBe(held);

      fireEvent.keyDown(screen.getByRole("menuitem", { name: "Suspend" }), { key: "Escape" });
      await act(() => vi.advanceTimersByTimeAsync(period));
      expect(snapshots()).toBe(held + 1);
    } finally {
      vi.useRealTimers();
    }
  });

  it("takes a second sample shortly after the first, so rates appear", async () => {
    const { mock, slide } = await open("overview");
    await waitFor(() => expect(callsOf(mock, "system_snapshot").length).toBeGreaterThanOrEqual(2), {
      timeout: 3000,
    });
    await waitFor(() => expect(within(slide()).getByTestId("total-cpu")).toHaveTextContent(/\d%/));
  });
});

describe("overview", () => {
  it("shows machine totals with history and the five busiest by processor and memory", async () => {
    const { slide } = await open("overview");
    await act(() => refreshSystem());
    expect(within(slide()).getByTestId("total-memory")).toHaveTextContent(/GB of 32\.00 GB/);
    expect(
      within(slide()).getByRole("img", { name: /Processor use over recent refreshes/ }),
    ).toBeInTheDocument();

    const byCpu = within(slide()).getByRole("list", { name: "By processor" });
    const byMemory = within(slide()).getByRole("list", { name: "By memory" });
    expect(within(byCpu).getAllByRole("listitem")).toHaveLength(5);
    expect(within(byMemory).getAllByRole("listitem")).toHaveLength(5);
    expect(within(byCpu).getAllByRole("listitem")[0]).toHaveTextContent("chrome.exe");
    expect(byCpu.querySelectorAll("[data-heavy='true']").length).toBeGreaterThan(0);

    await userEvent.click(trigger(byCpu, 112));
    await choose(screen.getByRole("menu"), "Force kill");
    expect(screen.getByRole("alertdialog")).toHaveTextContent("112");
  });
});

describe("process table", () => {
  it("shows processor, disk rates and connections, marking heavy values", async () => {
    const { slide } = await openProcess(112);
    await act(() => refreshSystem());
    for (const name of [/^CPU/, /^Read/, /^Write/, /^Conn\./]) {
      expect(within(slide()).getByRole("columnheader", { name })).toBeInTheDocument();
    }
    const [row] = within(slide()).getAllByTestId("process-row");
    expect(row?.querySelectorAll("[data-heavy='true']").length).toBeGreaterThanOrEqual(2);
    expect(row).toHaveTextContent("/s");
    expect(slide()).not.toHaveTextContent(/Network traffic per process cannot be measured/);
    expect(
      within(slide()).getByRole("button", { name: "Help: Network traffic" }),
    ).toBeInTheDocument();
  });
});

describe("ports", () => {
  const rows = (slide: HTMLElement) => within(slide).getAllByTestId("port-row");

  it("keeps developer ports only when asked", async () => {
    const { slide } = await open("ports");
    await userEvent.click(
      within(slide()).getByRole("switch", { name: "Developer ports (3000–9999)" }),
    );
    for (const row of rows(slide())) {
      const port = Number(row.children[1]?.textContent?.split(":").pop());
      expect(port).toBeGreaterThanOrEqual(3000);
      expect(port).toBeLessThanOrEqual(9999);
    }
  });

  it("opens a local listening port in the browser", async () => {
    const { mock, slide } = await open("ports");
    await userEvent.type(within(slide()).getByRole("searchbox"), "3000");
    await userEvent.click(
      within(slide()).getByRole("button", { name: "Open port 3000 in the browser" }),
    );
    expect(callsOf(mock, "open_local_port")[0]?.args).toEqual({ port: 3000 });
  });

  it("frees a port only after confirmation, and offers force when there is no window", async () => {
    const { mock, slide } = await open("ports");
    await userEvent.type(within(slide()).getByRole("searchbox"), "3000");
    await userEvent.click(
      within(slide()).getByRole("button", { name: /^Free port 3000 held by PID 120/ }),
    );
    const dialog = screen.getByRole("alertdialog", { name: "Free port 3000?" });
    expect(dialog).toHaveTextContent("node.exe");
    expect(dialog).toHaveTextContent("120");
    expect(dialog).toHaveTextContent("C:\\Program Files\\node\\node.exe");
    expect(dialog).toHaveTextContent("Unsaved data");
    expect(callsOf(mock, ...CHANGING)).toEqual([]);

    await userEvent.click(within(dialog).getByRole("button", { name: "Ask to close" }));
    const force = await screen.findByRole("alertdialog", { name: "Force kill node.exe?" });
    expect(force).toHaveTextContent("it has no window");
    await userEvent.click(within(force).getByRole("button", { name: "Force kill" }));
    await waitFor(() =>
      expect(callsOf(mock, "process_action").map((call) => call.args.action)).toEqual([
        "request_close",
        "kill",
      ]),
    );
  });

  it("will not free a port held by a protected process", async () => {
    const { slide } = await open("ports");
    act(() =>
      useSystem.setState((state) => ({
        ports: [{ ...(state.ports[0] as (typeof state.ports)[number]), pid: 4 }],
      })),
    );
    const button = within(slide()).getByRole("button", { name: /A system process/ });
    expect(button).toBeDisabled();
  });
});
