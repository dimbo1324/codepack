import { describe, expect, it } from "vitest";

import { buildTree } from "@/api/mock/fixtures";

import { applyOverride, countFiles, directoryPaths, filterTree, flattenTree } from "./tree";

const tree = buildTree({});

describe("filterTree", () => {
  it("returns the same tree when no filter is active", () => {
    expect(filterTree(tree, { query: " ", status: "all" })).toBe(tree);
  });

  it("keeps directories that lead to a match and drops the rest", () => {
    const filtered = filterTree(tree, { query: "cartmath", status: "all" });
    expect(filtered && countFiles(filtered)).toBe(2);
    const rows = filtered ? flattenTree(filtered, new Set(), true) : [];
    expect(rows.map((row) => row.node.name)).toEqual([
      "src",
      "cart",
      "cartMath.ts",
      "cartMath.test.ts",
    ]);
  });

  it("filters by status, and yields null when nothing matches", () => {
    const warnings = filterTree(tree, { query: "", status: "warning" });
    expect(warnings && countFiles(warnings)).toBe(3);
    expect(filterTree(tree, { query: "no-such-file", status: "all" })).toBeNull();
  });
});

describe("flattenTree", () => {
  it("shows only top-level rows when nothing is expanded", () => {
    const rows = flattenTree(tree, new Set(), false);
    expect(rows.every((row) => row.depth === 0)).toBe(true);
    expect(rows.some((row) => row.node.name === "README.md")).toBe(true);
  });

  it("opens exactly the expanded directories", () => {
    const rows = flattenTree(tree, new Set(["src"]), false);
    const src = rows.find((row) => row.node.path === "src");
    expect(src?.open).toBe(true);
    expect(rows.some((row) => row.node.path === "src\\main.ts" && row.depth === 1)).toBe(true);
    expect(rows.some((row) => row.node.path === "src\\cart\\Cart.tsx")).toBe(false);
  });

  it("expand-all covers every directory", () => {
    const all = flattenTree(tree, new Set(directoryPaths(tree)), false);
    expect(all.filter((row) => !row.node.is_dir)).toHaveLength(countFiles(tree));
  });
});

describe("applyOverride", () => {
  it("sets, replaces and clears without mutating the input", () => {
    const start = { a: true };
    const next = applyOverride(start, "b", false);
    expect(next).toEqual({ a: true, b: false });
    expect(start).toEqual({ a: true });
    expect(applyOverride(next, "a", null)).toEqual({ b: false });
  });
});

describe("directory aggregation in the fixture", () => {
  it("marks a directory with any sensitive descendant as a warning", () => {
    const server = tree.children?.find((child) => child.name === "server");
    expect(server?.status).toBe("warning");
  });

  it("reflects a forced include on a sensitive file", () => {
    const forced = buildTree({ ".env": true });
    expect(forced.children?.find((child) => child.path === ".env")?.status).toBe("included");
  });
});
