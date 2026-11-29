import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";

import { cn } from "@/lib/cn";
import { scrollToIndex, visibleRange } from "@/lib/virtual";

interface VirtualListProps {
  count: number;
  rowHeight: number;
  renderRow(index: number): ReactNode;
  /** When set, the list scrolls just enough to show this row. */
  revealIndex?: number | null;
  className?: string;
  label: string;
  role?: "list" | "tree" | "rowgroup";
}

const OVERSCAN = 10;
/** Used until the viewport has been measured (and in a test DOM, which has no layout). */
const FALLBACK_VIEWPORT = 640;

export function VirtualList({
  count,
  rowHeight,
  renderRow,
  revealIndex = null,
  className,
  label,
  role = "list",
}: VirtualListProps) {
  const ref = useRef<HTMLDivElement | null>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [viewport, setViewport] = useState(0);

  useLayoutEffect(() => {
    const element = ref.current;
    if (!element) return;
    const measure = () => setViewport(element.clientHeight);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const element = ref.current;
    if (!element || revealIndex === null || revealIndex < 0) return;
    const height = element.clientHeight || FALLBACK_VIEWPORT;
    const target = scrollToIndex(revealIndex, element.scrollTop, height, rowHeight);
    if (target !== element.scrollTop) element.scrollTop = target;
  }, [revealIndex, rowHeight]);

  const range = visibleRange(scrollTop, viewport || FALLBACK_VIEWPORT, rowHeight, count, OVERSCAN);
  const rows: ReactNode[] = [];
  for (let index = range.start; index < range.end; index += 1) rows.push(renderRow(index));

  return (
    <div
      ref={ref}
      role={role}
      aria-label={label}
      aria-rowcount={count}
      onScroll={(event) => setScrollTop(event.currentTarget.scrollTop)}
      className={cn("min-h-0 flex-1 overflow-auto overscroll-contain", className)}
    >
      <div className="relative" style={{ height: range.totalHeight }}>
        <div
          className="absolute inset-x-0 top-0"
          style={{ transform: `translateY(${range.offsetTop}px)` }}
        >
          {rows}
        </div>
      </div>
    </div>
  );
}
