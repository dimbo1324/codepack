// Display-side path helpers. The backend owns every real filesystem decision; these only
// compose a suggested default (a folder plus a file name) and show a path's last segment.

/** The last path segment. Both separators, because history rows may come from another OS. */
export function baseName(path: string): string {
  const trimmed = path.replace(/[\\/]+$/, "");
  const index = Math.max(trimmed.lastIndexOf("\\"), trimmed.lastIndexOf("/"));
  return index === -1 ? trimmed : trimmed.slice(index + 1);
}

/** The folder holding the last segment, without its trailing separator — except for a
 * root, which keeps it. */
export function dirName(path: string): string {
  const trimmed = path.replace(/[\\/]+$/, "");
  const index = Math.max(trimmed.lastIndexOf("\\"), trimmed.lastIndexOf("/"));
  if (index === -1) return "";
  const parent = trimmed.slice(0, index);
  return parent === "" || /^[A-Za-z]:$/.test(parent) ? trimmed.slice(0, index + 1) : parent;
}

/** Joins with whichever separator `directory` already uses. */
export function joinPath(directory: string, name: string): string {
  const separator = directory.includes("\\") && !directory.includes("/") ? "\\" : "/";
  const trimmed = directory.replace(/[\\/]+$/, "");
  if (trimmed === "") return `${separator}${name}`;
  return `${trimmed}${separator}${name}`;
}

/** Swaps the extension of the last segment, or appends one when it has none. */
export function replaceExtension(path: string, extension: string): string {
  const name = baseName(path);
  const dot = name.lastIndexOf(".");
  const stem = dot > 0 ? name.slice(0, dot) : name;
  return `${path.slice(0, path.length - name.length)}${stem}.${extension}`;
}
