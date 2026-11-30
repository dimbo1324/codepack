import { createRef } from "react";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { useGuide } from "@/store/guide";
import { DEFAULT_PREFERENCES, usePreferences } from "@/store/preferences";

import { Dialog } from "./Dialog";
import { HelpHint } from "./HelpHint";
import { Panel } from "./layout";

beforeEach(() => {
  usePreferences.setState({ ...DEFAULT_PREFERENCES, slideByModule: {}, projects: [] });
  useGuide.setState({ anchor: null });
});

describe("HelpHint", () => {
  it("is a named button that shows a short tooltip on hover and hides it on Escape", async () => {
    render(<HelpHint topic="pack.safeMode" about="Safety mode" />);
    const button = screen.getByRole("button", { name: "Help: Safety mode" });
    await userEvent.hover(button);
    expect(screen.getByRole("tooltip")).toHaveTextContent(/left out of the bundle/);
    expect(button).toHaveAttribute("aria-describedby", screen.getByRole("tooltip").id);
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("tooltip")).toBeNull();
  });

  it("opens a dialog with the fuller text on click and closes it with Escape", async () => {
    render(<HelpHint topic="pack.safeMode" about="Safety mode" />);
    await userEvent.click(screen.getByRole("button", { name: "Help: Safety mode" }));
    const dialog = screen.getByRole("dialog", { name: "Safety mode" });
    expect(dialog).toHaveTextContent(/Balanced: the default/);
    expect(screen.getByRole("button", { name: "Open in the Guide" })).toBeInTheDocument();
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("jumps to the matching Guide section", async () => {
    render(<HelpHint topic="pack.safeMode" about="Safety mode" />);
    await userEvent.click(screen.getByRole("button", { name: "Help: Safety mode" }));
    await userEvent.click(screen.getByRole("button", { name: "Open in the Guide" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(useGuide.getState().anchor).toBe("pack-safety");
    expect(usePreferences.getState().activeModule).toBe("guide");
  });

  it("speaks Russian when Russian is selected", async () => {
    usePreferences.setState({ language: "ru" });
    render(<HelpHint topic="pack.safeMode" about="Режим" />);
    await userEvent.click(screen.getByRole("button", { name: "Справка: Режим" }));
    expect(screen.getByRole("button", { name: "Открыть в Руководстве" })).toBeInTheDocument();
  });

  it("closes only the tooltip on Escape, leaving an enclosing dialog open", async () => {
    const onClose = vi.fn();
    render(
      <Dialog title="Outer" initialFocus={createRef()} footer={null} onClose={onClose}>
        <HelpHint topic="pack.safeMode" about="Safety mode" />
      </Dialog>,
    );
    await userEvent.hover(screen.getByRole("button", { name: "Help: Safety mode" }));
    expect(screen.getByRole("tooltip")).toBeInTheDocument();
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("tooltip")).toBeNull();
    expect(onClose).not.toHaveBeenCalled();
    await userEvent.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("keeps a panel heading's accessible name to just its title", async () => {
    render(
      <Panel title="Safety" help="pack.safeMode">
        body
      </Panel>,
    );
    expect(screen.getByRole("heading", { name: "Safety" })).toBeInTheDocument();
    const button = screen.getByRole("button", { name: "Help: Safety" });
    expect(button.closest("h3")).toBeNull();
    await userEvent.hover(button);
    expect(button).toHaveAttribute("aria-describedby", screen.getByRole("tooltip").id);
  });
});
