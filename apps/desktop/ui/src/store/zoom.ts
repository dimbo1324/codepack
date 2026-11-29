// The window zoom: one store so the keyboard, the wheel, the dock and the Settings slider
// agree. Applying (`setUiZoom`) and persisting (`saveUiZoom`) are separate on purpose:
// startup applies a monitor-derived factor without recording it as the user's choice.
import { create } from "zustand";

import { monitorZoom, saveUiZoom, setUiZoom, startupZoom } from "@/api/client";
import { clampZoom, stepZoom, ZOOM_MAX, ZOOM_MIN, type ZoomAction } from "@/lib/zoomMath";

interface ZoomState {
  current: number;
  auto: boolean;
}

export const useZoom = create<ZoomState>()(() => ({ current: 1, auto: true }));

const ignore = () => undefined;

export async function setZoom(factor: number): Promise<void> {
  const next = clampZoom(factor);
  await setUiZoom(next);
  useZoom.setState({ current: next, auto: false });
  void saveUiZoom(next).catch(ignore);
}

export const zoomIn = () => setZoom(stepZoom(useZoom.getState().current, 1));
export const zoomOut = () => setZoom(stepZoom(useZoom.getState().current, -1));

/** Back to what this monitor suggests — not to 100% — and the only route that turns
 * `auto` back on. */
export async function resetZoom(): Promise<void> {
  const derived = clampZoom(await monitorZoom());
  await setUiZoom(derived);
  useZoom.setState({ current: derived, auto: true });
  void saveUiZoom(derived, true).catch(ignore);
}

export async function initZoom(auto: boolean): Promise<void> {
  const factor = clampZoom(await startupZoom());
  await setUiZoom(factor);
  useZoom.setState({ current: factor, auto });
}

export function runZoom(action: ZoomAction): Promise<void> {
  if (action === "in") return zoomIn();
  if (action === "out") return zoomOut();
  return resetZoom();
}

export const canZoomIn = (current: number) => current < ZOOM_MAX;
export const canZoomOut = (current: number) => current > ZOOM_MIN;
