import { ChevronRight, File, Folder, Minus, Plus, RotateCcw } from "lucide-react";

import type { FileStatus } from "@/api/types";
import { useLanguage, useT } from "@/i18n/useT";
import { cn } from "@/lib/cn";
import { reasonLabel } from "@/lib/reasons";
import { formatBytes } from "@/lib/format";
import type { TreeRow } from "@/lib/tree";
import { Badge, type Tone } from "@/ui/layout";
import { VirtualList } from "@/ui/VirtualList";

const ROW_HEIGHT = 30;
const INDENT_PX = 14;

const STATUS_TONE: Record<FileStatus, Tone> = {
  included: "success",
  excluded: "neutral",
  warning: "warning",
};

const STATUS_TEXT: Record<FileStatus, string> = {
  included: "text-success",
  excluded: "text-fg-3",
  warning: "text-warning",
};

interface PreviewTreeProps {
  rows: TreeRow[];
  overrides: Record<string, boolean>;
  forceOpen: boolean;
  onToggle(path: string): void;
  onOverride(path: string, include: boolean | null): void;
}

export function PreviewTree({
  rows,
  overrides,
  forceOpen,
  onToggle,
  onOverride,
}: PreviewTreeProps) {
  const t = useT();
  const language = useLanguage();

  const renderRow = (index: number) => {
    const row = rows[index];
    if (!row) return null;
    const { node, depth, open } = row;
    const override = node.is_dir ? undefined : overrides[node.path];
    return (
      <div
        key={node.path}
        role="treeitem"
        aria-level={depth + 1}
        aria-expanded={node.is_dir ? open : undefined}
        className="group flex h-[30px] items-center gap-2 border-b border-line/40 pr-2 text-[length:var(--text-sm)] hover:bg-surface-2"
        style={{ paddingLeft: depth * INDENT_PX + 6 }}
      >
        {node.is_dir ? (
          <button
            type="button"
            aria-label={node.name}
            disabled={forceOpen}
            onClick={() => onToggle(node.path)}
            className="grid size-5 shrink-0 place-items-center rounded text-fg-3 hover:text-fg disabled:opacity-40"
          >
            <ChevronRight
              className={cn("size-3.5 transition-transform", open && "rotate-90")}
              aria-hidden
            />
          </button>
        ) : (
          <span className="size-5 shrink-0" />
        )}
        {node.is_dir ? (
          <Folder className={cn("size-3.5 shrink-0", STATUS_TEXT[node.status])} aria-hidden />
        ) : (
          <File className={cn("size-3.5 shrink-0", STATUS_TEXT[node.status])} aria-hidden />
        )}
        <span className="min-w-0 truncate" title={node.path}>
          {node.name}
        </span>
        {!node.is_dir && node.size !== null && (
          <span className="num shrink-0 text-[length:var(--text-2xs)] text-fg-3">
            {formatBytes(node.size, language)}
          </span>
        )}
        <Badge tone={STATUS_TONE[node.status]}>{t(`preview.status.${node.status}`)}</Badge>
        {override !== undefined && (
          <Badge tone="accent">
            {override ? t("preview.override.forcedIn") : t("preview.override.forcedOut")}
          </Badge>
        )}
        {node.reason && (
          <span
            className="min-w-0 flex-1 truncate text-[length:var(--text-xs)] text-fg-3"
            title={reasonLabel(t, node.reason)}
          >
            {reasonLabel(t, node.reason)}
          </span>
        )}
        {!node.is_dir && (
          <span className="ml-auto flex shrink-0 gap-0.5 opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100">
            <button
              type="button"
              className="btn btn-ghost btn-sm btn-icon"
              title={t("preview.override.include")}
              aria-label={`${t("preview.override.include")}: ${node.path}`}
              onClick={() => onOverride(node.path, true)}
            >
              <Plus className="size-3" aria-hidden />
            </button>
            <button
              type="button"
              className="btn btn-ghost btn-sm btn-icon"
              title={t("preview.override.exclude")}
              aria-label={`${t("preview.override.exclude")}: ${node.path}`}
              onClick={() => onOverride(node.path, false)}
            >
              <Minus className="size-3" aria-hidden />
            </button>
            {override !== undefined && (
              <button
                type="button"
                className="btn btn-ghost btn-sm btn-icon"
                title={t("preview.override.reset")}
                aria-label={`${t("preview.override.reset")}: ${node.path}`}
                onClick={() => onOverride(node.path, null)}
              >
                <RotateCcw className="size-3" aria-hidden />
              </button>
            )}
          </span>
        )}
      </div>
    );
  };

  return (
    <VirtualList
      role="tree"
      label={t("pack.preview")}
      count={rows.length}
      rowHeight={ROW_HEIGHT}
      renderRow={renderRow}
      className="max-h-[min(60vh,560px)] min-h-[200px] rounded-[var(--radius-sm)] border border-line bg-surface-1"
    />
  );
}
