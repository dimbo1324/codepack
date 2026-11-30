import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { renderApp, resetStores } from "@/test/harness";

const scrollIntoView = vi.fn();

beforeEach(() => {
  resetStores();
  scrollIntoView.mockClear();
  Element.prototype.scrollIntoView = scrollIntoView;
});

describe("the shell", () => {
  it("shows no key badge anywhere, in the bar or in the map", async () => {
    await renderApp();
    expect(document.querySelector(".kbd")).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: /Map/ }));
    expect(document.querySelector(".kbd")).toBeNull();
  });

  it("puts the explanation of a slide behind a question mark in its header", async () => {
    await renderApp();
    const slide = document.querySelector<HTMLElement>('section[data-slide-id="project"]');
    if (!slide) throw new Error("the project slide is not mounted");
    await userEvent.click(within(slide).getByRole("button", { name: "Help: Project" }));
    expect(screen.getByRole("dialog", { name: "Project" })).toHaveTextContent(
      /Nothing is copied, changed or sent anywhere/,
    );
  });

  it("opens the Guide, last in the bar, at the section a hint links to", async () => {
    await renderApp();
    const slide = document.querySelector<HTMLElement>('section[data-slide-id="project"]');
    if (!slide) throw new Error("the project slide is not mounted");
    await userEvent.click(within(slide).getByRole("button", { name: "Help: Project" }));
    await userEvent.click(screen.getByRole("button", { name: "Open in the Guide" }));
    const guide = await waitFor(() => {
      const found = document.querySelector<HTMLElement>('section[data-slide-id="guide"]');
      if (!found) throw new Error("the guide is not mounted yet");
      return found;
    });
    const heading = within(guide).getByRole("heading", { name: "Pack: choosing the project" });
    await waitFor(() => expect(scrollIntoView.mock.contexts).toContain(heading.parentElement));
    expect(screen.getByTestId("module-guide")).toHaveAttribute("aria-current", "page");
  });
});
