const MAX_LISTED_PATHS = 20;

/** The paste-ready text `watch_clipboard_auto_update` puts on the clipboard. `+` marks a
 * count that is a floor because the backend truncated the list. */
export function formatWatchSummary(
  changedPaths: readonly string[],
  projectRoot: string | null,
  truncated = false,
): string {
  const count = truncated ? `${changedPaths.length}+` : `${changedPaths.length}`;
  const heading =
    projectRoot === null || projectRoot === ""
      ? `${count} file(s) changed`
      : `${count} file(s) changed in ${projectRoot}`;
  if (changedPaths.length === 0) return heading;

  const listed = changedPaths.slice(0, MAX_LISTED_PATHS).map((path) => `- ${path}`);
  const remaining = changedPaths.length - listed.length;
  const lines = remaining > 0 ? [...listed, `- … and ${remaining} more`] : listed;
  return [heading, ...lines].join("\n");
}
