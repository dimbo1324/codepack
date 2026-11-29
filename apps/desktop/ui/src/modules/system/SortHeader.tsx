import { ArrowDown, ArrowUp } from "lucide-react";

import { cn } from "@/lib/cn";
import type { Sort } from "@/lib/systemTables";

interface SortHeaderProps<K extends string> {
  label: string;
  title?: string;
  column: K;
  sort: Sort<K>;
  onSort(column: K): void;
  align?: "left" | "right";
}

export function SortHeader<K extends string>({
  label,
  title,
  column,
  sort,
  onSort,
  align = "left",
}: SortHeaderProps<K>) {
  const active = sort.key === column;
  const Arrow = sort.direction === "asc" ? ArrowUp : ArrowDown;
  return (
    <button
      type="button"
      role="columnheader"
      title={title}
      aria-sort={active ? (sort.direction === "asc" ? "ascending" : "descending") : "none"}
      onClick={() => onSort(column)}
      className={cn(
        "flex min-w-0 items-center gap-1 uppercase hover:text-fg",
        align === "right" && "justify-end",
        active && "text-fg",
      )}
    >
      <span className="truncate">{label}</span>
      {active && <Arrow className="size-3 shrink-0" aria-hidden />}
    </button>
  );
}
