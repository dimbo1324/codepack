import type {
  InventoryGroup,
  InventoryPlan,
  InventoryPlannedSection,
  InventoryQuestion,
  InventoryReport,
  InventorySection,
} from "@/api/types";
import { isTranslationKey, type Translate } from "@/i18n/translate";

export const INVENTORY_GROUPS: ReadonlyArray<InventoryGroup> = [
  "system",
  "hardware",
  "storage",
  "network",
  "devices",
  "power",
  "accounts",
  "software",
  "developer",
  "browsers",
  "personalization",
  "security",
  "events",
  "data",
];

/** The statuses the result counts, in display order; a timeout counts as a failure. */
export const COUNTED_STATUSES = ["ok", "partial", "failed", "skipped", "unavailable"] as const;
export type CountedStatus = (typeof COUNTED_STATUSES)[number];

export const groupLabel = (t: Translate, group: InventoryGroup): string =>
  t(`inventory.group.${group}`);

/** A section's title in the interface language, falling back to the one the backend sent
 * for an id this build does not know. */
export function sectionTitle(t: Translate, id: string, fallback: string): string {
  const key = `inventory.section.${id}`;
  return isTranslationKey(key) ? t(key) : fallback;
}

/** The groups that have at least one section this system can run, in display order, with
 * how many that is. */
export function availableGroups(
  plan: InventoryPlan,
): Array<{ group: InventoryGroup; count: number }> {
  return INVENTORY_GROUPS.map((group) => ({
    group,
    count: plan.sections.filter((s) => s.group === group && s.available).length,
  })).filter((entry) => entry.count > 0);
}

/** The section ids to ask for: none (meaning every section) when every available group is
 * chosen, otherwise the available sections of the chosen groups. */
export function chosenSectionIds(plan: InventoryPlan, selected: ReadonlySet<InventoryGroup>) {
  const everyGroup = availableGroups(plan).every((entry) => selected.has(entry.group));
  if (everyGroup) return [];
  return plan.sections.filter((s) => s.available && selected.has(s.group)).map((s) => s.id);
}

/** How many of the chosen sections need administrator rights this run does not have. */
export function sectionsNeedingAdmin(
  sections: ReadonlyArray<InventoryPlannedSection>,
  selected: ReadonlySet<InventoryGroup>,
): number {
  return sections.filter((s) => s.available && s.admin === "required" && selected.has(s.group))
    .length;
}

export function questionText(
  t: Translate,
  question: InventoryQuestion,
  skippedSections: number,
): string {
  switch (question.id) {
    case "continue_without_admin":
      return t("inventory.question.continue_without_admin", { count: skippedSections });
    case "include_secrets":
      return t("inventory.question.include_secrets");
    default:
      return question.prompt;
  }
}

/** The result folder as the person knows it: the backend never sends the `\\?\` prefix,
 * but one that slipped through would be noise. */
export function folderLabel(folder: string): string {
  return folder.startsWith("\\\\?\\") ? folder.slice(4) : folder;
}

export function countOf(report: InventoryReport, status: CountedStatus): number {
  const { counts } = report;
  return status === "failed" ? counts.failed + counts.timed_out : counts[status];
}

export function needsAttention(section: InventorySection): boolean {
  return section.status !== "ok";
}

export function wroteSecrets(report: InventoryReport): boolean {
  return report.include_secrets && report.sections.some((s) => s.secret_files.length > 0);
}
