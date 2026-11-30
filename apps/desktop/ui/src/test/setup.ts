import "@testing-library/jest-dom/vitest";

import { cleanup, configure } from "@testing-library/react";
import { afterEach, vi } from "vitest";

// The suite runs one worker per file in parallel; on a machine that is also compiling,
// a mocked command can take longer than the library's 1 s default to settle, and the
// failures moved from file to file between runs. The expectations are unchanged — only
// how long `waitFor`/`findBy*` keep looking before they give up.
configure({ asyncUtilTimeout: 5000 });

class ResizeObserverStub {
  observe(): void {}
  unobserve(): void {}
  disconnect(): void {}
}

if (!("ResizeObserver" in globalThis)) vi.stubGlobal("ResizeObserver", ResizeObserverStub);

if (!window.matchMedia) {
  vi.stubGlobal(
    "matchMedia",
    (query: string): MediaQueryList =>
      ({
        matches: false,
        media: query,
        onchange: null,
        addListener: () => {},
        removeListener: () => {},
        addEventListener: () => {},
        removeEventListener: () => {},
        dispatchEvent: () => false,
      }) as MediaQueryList,
  );
}

afterEach(() => {
  cleanup();
  localStorage.clear();
});
