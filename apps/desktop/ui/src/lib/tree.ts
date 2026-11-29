// Preview-tree shaping. Filtering rebuilds a pruned tree in one pass (a directory survives
// when any file under it does), and flattening turns the visible part into rows a
// virtual list can render — a real project's preview is tens of thousands of nodes.
import type { FileStatus, TreeNode } from "@/api/types";

export interface TreeFilter {
  query: string;
  status: FileStatus | "all";
}

export interface TreeRow {
  node: TreeNode;
  depth: number;
  open: boolean;
}

export function isFilterActive(filter: TreeFilter): boolean {
  return filter.query.trim().length > 0 || filter.status !== "all";
}

export function filterTree(node: TreeNode, filter: TreeFilter): TreeNode | null {
  if (!isFilterActive(filter)) return node;
  const needle = filter.query.trim().toLowerCase();
  if (!node.is_dir) {
    const matchesQuery = !needle || node.path.toLowerCase().includes(needle);
    const matchesStatus = filter.status === "all" || node.status === filter.status;
    return matchesQuery && matchesStatus ? node : null;
  }
  const children = (node.children ?? [])
    .map((child) => filterTree(child, filter))
    .filter((child): child is TreeNode => child !== null);
  return children.length > 0 ? { ...node, children } : null;
}

/** Files only: directories are synthetic and would inflate a match count. */
export function countFiles(node: TreeNode): number {
  if (!node.is_dir) return 1;
  return (node.children ?? []).reduce((total, child) => total + countFiles(child), 0);
}

export function directoryPaths(node: TreeNode): string[] {
  if (!node.is_dir) return [];
  const own = node.path === "" ? [] : [node.path];
  return [...own, ...(node.children ?? []).flatMap(directoryPaths)];
}

/** The root itself is the project and is not a row; its children start at depth 0.
 * `forceOpen` opens every directory, used while a filter is active so no match hides
 * behind a collapsed parent. */
export function flattenTree(
  root: TreeNode,
  expanded: ReadonlySet<string>,
  forceOpen: boolean,
): TreeRow[] {
  const rows: TreeRow[] = [];
  const walk = (node: TreeNode, depth: number) => {
    const open = node.is_dir && (forceOpen || expanded.has(node.path));
    rows.push({ node, depth, open });
    if (open) for (const child of node.children ?? []) walk(child, depth + 1);
  };
  for (const child of root.children ?? []) walk(child, 0);
  return rows;
}

export function applyOverride(
  overrides: Record<string, boolean>,
  path: string,
  include: boolean | null,
): Record<string, boolean> {
  const next = { ...overrides };
  if (include === null) delete next[path];
  else next[path] = include;
  return next;
}
