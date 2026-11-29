// Shaping a disk scan's report for display. The numbers all come from the backend; this
// only names, groups and orders them.
import type { Reclaimable } from "@/api/types";
import type { Translate, TranslationKey } from "@/i18n/translate";

import { joinPath } from "./paths";

const CATEGORY_KEYS: Record<string, TranslationKey> = {
  node_modules: "disk.category.node_modules",
  rust_target: "disk.category.rust_target",
  python_venv: "disk.category.python_venv",
  python_cache: "disk.category.python_cache",
  build_output: "disk.category.build_output",
  gradle_cache: "disk.category.gradle_cache",
  dotnet_build: "disk.category.dotnet_build",
  maven_target: "disk.category.maven_target",
};

/** An unknown category is shown as the backend named it. */
export function categoryLabel(t: Translate, category: string): string {
  const key = CATEGORY_KEYS[category];
  return key ? t(key) : category;
}

export interface ReclaimGroup {
  category: string;
  bytes: number;
  files: number;
  items: Reclaimable[];
}

/** Grouped by category, the largest group and the largest directory first. */
export function groupReclaimable(items: readonly Reclaimable[]): ReclaimGroup[] {
  const groups = new Map<string, ReclaimGroup>();
  for (const item of items) {
    const group = groups.get(item.category) ?? {
      category: item.category,
      bytes: 0,
      files: 0,
      items: [],
    };
    group.bytes += item.bytes;
    group.files += item.files;
    group.items.push(item);
    groups.set(item.category, group);
  }
  for (const group of groups.values()) group.items.sort((a, b) => b.bytes - a.bytes);
  return [...groups.values()].sort((a, b) => b.bytes - a.bytes);
}

const ABSOLUTE = /^(?:[A-Za-z]:[\\/]|[\\/])/;

/** A report entry's path as the filesystem commands need it: used as it is when absolute,
 * otherwise taken from the scanned root. */
export function entryPath(root: string, path: string): string {
  return ABSOLUTE.test(path) ? path : joinPath(root, path);
}
