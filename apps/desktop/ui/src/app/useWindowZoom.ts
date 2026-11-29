import { useEffect } from "react";

import { zoomShortcut } from "@/lib/zoomMath";
import { runZoom, zoomIn, zoomOut } from "@/store/zoom";

const ignore = () => undefined;

/** Ctrl +/−/0 and Ctrl+wheel. The webview zooms on Ctrl+wheel by itself, which would
 * leave the readout wrong, so the gesture is taken over rather than added to. */
export function useWindowZoom(enabled: boolean): void {
  useEffect(() => {
    if (!enabled) return;
    const onKeyDown = (event: KeyboardEvent) => {
      const action = zoomShortcut(event);
      if (!action) return;
      event.preventDefault();
      void runZoom(action).catch(ignore);
    };
    const onWheel = (event: WheelEvent) => {
      if ((!event.ctrlKey && !event.metaKey) || event.deltaY === 0) return;
      event.preventDefault();
      void (event.deltaY < 0 ? zoomIn() : zoomOut()).catch(ignore);
    };
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("wheel", onWheel, { passive: false });
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("wheel", onWheel);
    };
  }, [enabled]);
}
