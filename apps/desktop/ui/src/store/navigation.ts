import { usePreferences } from "./preferences";

/** Moves to a slide by id, switching module if needed. Slides are remembered by id, so
 * this needs no knowledge of the module registry's order. */
export function navigate(moduleId: string, slideId: string): void {
  usePreferences.getState().navigate(moduleId, slideId);
}
