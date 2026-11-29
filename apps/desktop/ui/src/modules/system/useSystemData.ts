import { useEffect } from "react";

import { useSlideActive } from "@/modules/slideContext";
import { usePreferences } from "@/store/preferences";
import { AUTO_REFRESH_SECONDS, refreshSystem, type SystemPart, useSystem } from "@/store/system";

const MS_PER_SECOND = 1000;

/**
 * Loads on first show, and auto-refreshes only while this slide is the one on screen
 * and the window is visible — a hidden table polling the OS is work nobody sees.
 */
export function useSystemData(part: SystemPart): void {
  const active = useSlideActive();
  const auto = usePreferences((state) => state.systemAutoRefresh);
  const loaded = useSystem((state) => state.loaded);

  useEffect(() => {
    if (active && !loaded) void refreshSystem("all");
  }, [active, loaded]);

  useEffect(() => {
    if (!active || !auto) return;
    const handle = setInterval(() => {
      if (document.visibilityState === "visible") void refreshSystem(part);
    }, AUTO_REFRESH_SECONDS * MS_PER_SECOND);
    return () => clearInterval(handle);
  }, [active, auto, part]);
}
