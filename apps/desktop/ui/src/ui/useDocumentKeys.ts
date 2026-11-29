import { useEffect, useRef } from "react";

/**
 * Keys for an overlay, heard on the document: it keeps answering Escape and Tab even when
 * focus has slipped outside it, for example after a notification above it was dismissed.
 */
export function useDocumentKeys(handler: (event: KeyboardEvent) => void): void {
  const latest = useRef(handler);
  useEffect(() => {
    latest.current = handler;
  });
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => latest.current(event);
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, []);
}
