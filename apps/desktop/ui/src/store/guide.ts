// Which Guide section to scroll to next. Set by a help dialog's "Open in the Guide" link
// and consumed by the Guide screen, which clears it once it has scrolled.
import { create } from "zustand";

import type { GuideAnchor } from "@/i18n/guide";

import { navigate } from "./navigation";

interface GuideState {
  anchor: GuideAnchor | null;
  setAnchor(anchor: GuideAnchor | null): void;
}

export const useGuide = create<GuideState>()((set) => ({
  anchor: null,
  setAnchor: (anchor) => set({ anchor }),
}));

export const GUIDE_MODULE_ID = "guide";
export const GUIDE_SLIDE_ID = "guide";

export function openGuideAt(anchor: GuideAnchor): void {
  useGuide.getState().setAnchor(anchor);
  navigate(GUIDE_MODULE_ID, GUIDE_SLIDE_ID);
}
