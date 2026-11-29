import { render, screen } from "@testing-library/react";

import { createMockTransport, type MockOptions, type MockTransport } from "@/api/mock";
import { setTransport } from "@/api/transport";
import { App } from "@/app/App";
import { CONSENT_VERSION } from "@/lib/consent";
import { resetAiRun } from "@/store/pack/aiRun";
import { resetArchiveRun } from "@/store/pack/archiveRun";
import { resetSession } from "@/store/pack/session";
import { resetSingleFile } from "@/store/pack/singleFileRun";
import { resetSterile } from "@/store/pack/sterileRun";
import { DEFAULT_PREFERENCES, type Preferences, usePreferences } from "@/store/preferences";
import { useShell } from "@/store/shell";
import { resetSystem } from "@/store/system";
import { useToasts } from "@/store/toasts";
import { useZoom } from "@/store/zoom";

export function resetStores(preferences: Partial<Preferences> = {}): void {
  resetSession();
  resetArchiveRun();
  resetSingleFile();
  resetSterile();
  resetAiRun();
  resetSystem();
  usePreferences.setState({ ...DEFAULT_PREFERENCES, slideByModule: {}, ...preferences });
  useShell.setState({ appInfo: null, mapOpen: false, focused: false, dropTarget: null });
  useToasts.setState({ items: [] });
  useZoom.setState({ current: 1, auto: true });
}

export function installMock(options: MockOptions = {}): MockTransport {
  const mock = createMockTransport({ tickMs: 5, ...options });
  setTransport(mock);
  return mock;
}

export interface RenderedApp {
  mock: MockTransport;
}

/** Renders the whole app against the mock backend with consent already given, and waits
 * until the workspace is on screen. */
export async function renderApp(
  options: MockOptions = {},
  preferences: Partial<Preferences> = {},
): Promise<RenderedApp> {
  const mock = installMock(options);
  resetStores({ consentVersion: CONSENT_VERSION, seededFromSettings: true, ...preferences });
  render(<App />);
  await screen.findByTestId("dock-position");
  return { mock };
}
