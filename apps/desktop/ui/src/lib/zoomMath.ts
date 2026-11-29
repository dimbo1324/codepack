// The window zoom factor's arithmetic. The range restates `Config::ui_zoom`'s clamp; the
// backend clamps again.
export const ZOOM_MIN = 0.7;
export const ZOOM_MAX = 1.5;
export const ZOOM_STEP = 0.05;
const HUNDREDTHS = 100;

export function roundZoom(factor: number): number {
  return Math.round(factor * HUNDREDTHS) / HUNDREDTHS;
}

export function clampZoom(factor: number): number {
  if (!Number.isFinite(factor)) return 1;
  return roundZoom(Math.min(Math.max(factor, ZOOM_MIN), ZOOM_MAX));
}

/** The next multiple of the step in `direction`, computed in integer hundredths: in
 * floats `1.2 / 0.05` is `23.999…`, and stepping up from 1.20 would land on 1.20 again. */
export function stepZoom(factor: number, direction: 1 | -1): number {
  const cents = Math.round(factor * HUNDREDTHS);
  const stepCents = Math.round(ZOOM_STEP * HUNDREDTHS);
  const grid =
    direction === 1 ? Math.floor(cents / stepCents) + 1 : Math.ceil(cents / stepCents) - 1;
  return clampZoom((grid * stepCents) / HUNDREDTHS);
}

export type ZoomAction = "in" | "out" | "reset";

export function zoomShortcut(
  event: Pick<KeyboardEvent, "ctrlKey" | "metaKey" | "altKey" | "key">,
): ZoomAction | null {
  if (!event.ctrlKey && !event.metaKey) return null;
  if (event.altKey) return null;
  switch (event.key) {
    case "+":
    case "=":
    case "Add":
      return "in";
    case "-":
    case "_":
    case "Subtract":
      return "out";
    case "0":
      return "reset";
    default:
      return null;
  }
}
