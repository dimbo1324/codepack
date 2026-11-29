import type { Finding } from "@/api/types";

export type SeverityFilter = "all" | "critical" | "warning";

export function filterFindings(
  findings: readonly Finding[],
  severity: SeverityFilter,
  query: string,
) {
  const needle = query.trim().toLowerCase();
  return findings.filter((finding) => {
    if (severity === "critical" && finding.severity !== "critical") return false;
    if (severity === "warning" && finding.severity === "critical") return false;
    if (!needle) return true;
    return (
      finding.file.toLowerCase().includes(needle) ||
      finding.rule.toLowerCase().includes(needle) ||
      finding.message.toLowerCase().includes(needle)
    );
  });
}

/** Grouped in the scanner's own order, so a rescan does not reshuffle the list. */
export function groupByFile(findings: readonly Finding[]): [string, Finding[]][] {
  const groups = new Map<string, Finding[]>();
  for (const finding of findings) {
    const bucket = groups.get(finding.file);
    if (bucket) bucket.push(finding);
    else groups.set(finding.file, [finding]);
  }
  return [...groups.entries()];
}
