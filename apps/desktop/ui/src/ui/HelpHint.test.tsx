import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";

import { useGuide } from "@/store/guide";
import { DEFAULT_PREFERENCES, usePreferences } from "@/store/preferences";

import { HelpHint } from "./HelpHint";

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
});
