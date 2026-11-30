import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";

import type { MockOptions } from "@/api/mock";
import { AUTOSTART, ENVIRONMENT } from "@/api/mock/fixtures";
import { filterAutostart, groupBySource, isRevealable } from "@/lib/autostart";
import { filterVariables } from "@/lib/environment";
import { callsOf, renderApp, resetStores, slideElement } from "@/test/harness";

beforeEach(() => resetStores());

async function open(module: string, slide: string, options: MockOptions = {}) {
  const rendered = await renderApp(options, {
    activeModule: module,
    slideByModule: { [module]: slide },
  });
  return { ...rendered, slide: () => slideElement(slide) };
}

describe("module shortcuts", () => {
  it("reaches Disk, Environment and Autostart with Alt+3 to Alt+5, each with its hue", async () => {
    await renderApp();
    for (const [digit, module, hue] of [
      ["3", "disk", "244"],
      ["4", "environment", "260"],
      ["5", "autostart", "266"],
    ] as const) {
      await userEvent.keyboard(`{Alt>}[Digit${digit}]{/Alt}`);
      expect(document.documentElement.dataset.module).toBe(module);
      expect(document.documentElement.style.getPropertyValue("--module-hue")).toBe(hue);
    }
  });
});

describe("environment", () => {
  it("shows tools with versions and status", async () => {
    const { slide } = await open("environment", "tools");
    const rows = await within(slide()).findAllByTestId("tool-row");
    expect(rows).toHaveLength(ENVIRONMENT.tools.length);
    expect(rows[0]).toHaveTextContent("Git");
    expect(rows[0]).toHaveTextContent("2.51.0");
    expect(rows[0]).toHaveTextContent("Found");
    expect(slide()).toHaveTextContent("Not found");
    expect(slide()).toHaveTextContent("No answer");
    expect(slide()).toHaveTextContent("windows · x86_64");
  });

  it("reads the report once and again only on refresh", async () => {
    const { mock, slide } = await open("environment", "tools");
    await within(slide()).findAllByTestId("tool-row");
    await userEvent.click(screen.getByRole("button", { name: /^02 · Variables/ }));
    expect(callsOf(mock, "environment_report")).toHaveLength(1);
    await userEvent.click(
      await within(slideElement("variables")).findByRole("button", { name: "Refresh" }),
    );
    expect(callsOf(mock, "environment_report")).toHaveLength(2);
  });

  it("shows masked values as masked, with no way to reveal them", async () => {
    const { slide } = await open("environment", "variables");
    const rows = await within(slide()).findAllByTestId("variable-row");
    const token = rows.find((row) => row.textContent?.includes("GITHUB_TOKEN")) as HTMLElement;
    expect(token).toHaveTextContent("<REDACTED>");
    expect(token).toHaveTextContent("Masked");
    expect(within(token).queryByRole("button")).toBeNull();
    expect(within(slide()).queryByRole("button", { name: /reveal|unmask|show value/i })).toBeNull();
  });

  it("searches variables by name and by unmasked value only", async () => {
    expect(filterVariables(ENVIRONMENT.variables, "redacted")).toEqual([]);
    expect(filterVariables(ENVIRONMENT.variables, "code --wait").map((v) => v.name)).toEqual([
      "EDITOR",
    ]);
    const { slide } = await open("environment", "variables");
    await within(slide()).findAllByTestId("variable-row");
    await userEvent.type(within(slide()).getByRole("searchbox"), "token");
    expect(within(slide()).getByTestId("variable-count")).toHaveTextContent("1 of 7");
  });

  it("flags missing and duplicate PATH entries and can show only those", async () => {
    const { slide } = await open("environment", "path");
    expect(await within(slide()).findAllByTestId("path-row")).toHaveLength(6);
    await userEvent.click(within(slide()).getByRole("switch", { name: /^Problems only/ }));
    const rows = within(slide()).getAllByTestId("path-row");
    expect(rows).toHaveLength(2);
    expect(rows[0]).toHaveTextContent("old-sdk");
    expect(rows[0]).toHaveTextContent("Missing");
    expect(rows[0]?.children[0]).toHaveTextContent("4");
    expect(rows[1]).toHaveTextContent("Duplicate");
    expect(within(rows[0] as HTMLElement).queryByRole("button")).toBeNull();
  });
});

describe("autostart", () => {
  it("filters by scope and search, and groups by source", () => {
    expect(filterAutostart(AUTOSTART, "machine", "").map((entry) => entry.name)).toEqual([
      "SecurityHealth",
      "DriverCleanup",
    ]);
    expect(filterAutostart(AUTOSTART, "all", "slack")).toHaveLength(1);
    expect(groupBySource(AUTOSTART).map(([source]) => source)).toEqual([
      "registry_run",
      "registry_run_once",
      "startup_folder",
    ]);
  });

  it("reveals only locations a file manager can show", () => {
    expect(AUTOSTART.map(isRevealable)).toEqual([false, false, false, false, true]);
    expect(
      isRevealable({ ...(AUTOSTART[4] as (typeof AUTOSTART)[number]), location: "cron table" }),
    ).toBe(false);
  });

  it("lists entries by source and filters", async () => {
    const { slide } = await open("autostart", "entries");
    expect(await within(slide()).findAllByTestId("autostart-row")).toHaveLength(5);
    expect(within(slide()).getByRole("heading", { name: "Startup folder" })).toBeInTheDocument();
    expect(within(slide()).getAllByRole("switch")).toHaveLength(5);

    await userEvent.click(within(slide()).getByRole("radio", { name: "Machine" }));
    expect(within(slide()).getByTestId("autostart-count")).toHaveTextContent("2 of 5");
    await userEvent.type(within(slide()).getByRole("searchbox"), "driver");
    expect(within(slide()).getAllByTestId("autostart-row")).toHaveLength(1);
  });

  it("disables only the entries that may be switched, each with its reason", async () => {
    const { slide } = await open("autostart", "entries");
    await within(slide()).findAllByTestId("autostart-row");
    const named = (name: string) =>
      within(slide()).getByRole("switch", { name: `Start ${name} with the system` });
    expect(named("OneDrive")).toBeEnabled();
    expect(named("OneDrive")).toBeChecked();
    expect(named("Slack")).not.toBeChecked();
    expect(named("SecurityHealth")).toBeDisabled();
    expect(named("DriverCleanup")).toBeDisabled();
    expect(within(slide()).getAllByText("Needs administrator rights")).toHaveLength(2);
  });

  it("asks before disabling, writes only after the answer, and undoes from the toast", async () => {
    const { mock, slide } = await open("autostart", "entries");
    await within(slide()).findAllByTestId("autostart-row");
    const onedrive = () =>
      within(slide()).getByRole("switch", { name: "Start OneDrive with the system" });

    await userEvent.click(onedrive());
    const dialog = await screen.findByRole("alertdialog", { name: "Disable OneDrive?" });
    await userEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(callsOf(mock, "set_autostart_enabled")).toHaveLength(0);

    await userEvent.click(onedrive());
    await userEvent.click(
      within(await screen.findByRole("alertdialog")).getByRole("button", { name: "Disable" }),
    );
    expect(await screen.findByText("Disabled: OneDrive")).toBeInTheDocument();
    expect(callsOf(mock, "set_autostart_enabled")[0]?.args).toEqual({
      entryRef: { source: "registry_run", scope: "user", fingerprint: "fp-onedrive" },
      enabled: false,
    });
    expect(onedrive()).not.toBeChecked();

    await userEvent.click(screen.getByRole("button", { name: "Undo" }));
    expect(await screen.findByText("Enabled: OneDrive")).toBeInTheDocument();
    expect(onedrive()).toBeChecked();
    expect(callsOf(mock, "set_autostart_enabled")).toHaveLength(2);
  });

  it("switches on without asking", async () => {
    const { mock, slide } = await open("autostart", "entries");
    await within(slide()).findAllByTestId("autostart-row");
    await userEvent.click(
      within(slide()).getByRole("switch", { name: "Start Slack with the system" }),
    );
    expect(await screen.findByText("Enabled: Slack")).toBeInTheDocument();
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(callsOf(mock, "set_autostart_enabled")).toHaveLength(1);
  });

  it("says why a refused change failed and keeps the list", async () => {
    const { slide } = await open("autostart", "entries", {
      overrides: {
        set_autostart_enabled: () => {
          throw { code: "elevated", message: "homedeck is running as administrator" };
        },
      },
    });
    await within(slide()).findAllByTestId("autostart-row");
    await userEvent.click(
      within(slide()).getByRole("switch", { name: "Start Slack with the system" }),
    );
    expect(await screen.findByText("Could not change Slack")).toBeInTheDocument();
    expect(screen.getByText(/startup changes are off/)).toBeInTheDocument();
    expect(
      within(slide()).getByRole("switch", { name: "Start Slack with the system" }),
    ).not.toBeChecked();
  });

  it("reveals a file location and offers to copy a registry key", async () => {
    const { mock, slide } = await open("autostart", "entries");
    await within(slide()).findAllByTestId("autostart-row");
    await userEvent.click(
      within(slide()).getByRole("button", { name: /sync-notes\.lnk in the file manager/ }),
    );
    expect(mock.revealed).toEqual([AUTOSTART[4]?.location]);
    expect(
      within(slide()).getByRole("button", { name: "Copy the location of OneDrive" }),
    ).toBeInTheDocument();
  });
});
