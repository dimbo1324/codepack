import { createContext, useContext } from "react";

/** Whether the slide rendering this subtree is the one on screen. Slides stay mounted
 * after their first visit so their state survives; work that should pause while hidden
 * (auto-refresh, timers) reads this. */
export const SlideActiveContext = createContext(true);

export function useSlideActive(): boolean {
  return useContext(SlideActiveContext);
}
