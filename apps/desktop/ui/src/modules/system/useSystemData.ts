import { useEffect } from "react";

import { useSlideActive } from "@/modules/slideContext";
import { usePreferences } from "@/store/preferences";
import {
  AUTO_REFRESH_SECONDS,
  isSystemHeld,
  refreshSystem,
  type SystemPart,
  useSystem,
  WARMUP_DELAY_MS,
} from "@/store/system";

const MS_PER_SECOND = 1000;

/**
 * Loads on first show, reads once more shortly after so the rates have two samples, and
 * auto-refreshes only while this slide is the one on screen, the window is visible and no
 * process menu or dialog is open.
 */
export function useSystemData(part: SystemPart): void {
  const active = useSlideActive();
  const auto = usePreferences((state) => state.systemAutoRefresh);
  const loaded = useSystem((state) => state.loaded);
  const warmingUp = useSystem(
    (state) => state.history.length === 1 && state.history[0]?.cpu === null,
  );

  useEffect(() => {
    if (active && !loaded) void refreshSystem("all");
  }, [active, loaded]);

  useEffect(() => {
    if (!active || !warmingUp) return;
    const handle = setTimeout(() => {
      if (!isSystemHeld()) void refreshSystem("all");
    }, WARMUP_DELAY_MS);
    return () => clearTimeout(handle);
  }, [active, warmingUp]);

  useEffect(() => {
    if (!active || !auto) return;
    const handle = setInterval(() => {
      if (document.visibilityState === "visible" && !isSystemHeld()) void refreshSystem(part);
    }, AUTO_REFRESH_SECONDS * MS_PER_SECOND);
    return () => clearInterval(handle);
  }, [active, auto, part]);
}
