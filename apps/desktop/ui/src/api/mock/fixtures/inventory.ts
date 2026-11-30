import type {
  InventoryAdminNeed,
  InventoryGroup,
  InventoryPlan,
  InventoryPlannedSection,
  InventoryReport,
  InventorySection,
  InventoryStatus,
} from "../../types";

const section = (
  id: string,
  title: string,
  group: InventoryGroup,
  admin: InventoryAdminNeed = "no",
  note: string | null = null,
): InventoryPlannedSection => ({ id, title, group, available: note === null, admin, note });

/** A short, believable plan: a normal (not elevated) Windows account. */
export const INVENTORY_PLAN: InventoryPlan = {
  os: "windows",
  elevated: false,
  default_destination: "C:\\Users\\orbit\\Desktop",
  questions: [
    {
      id: "continue_without_admin",
      prompt:
        "This is not running with administrator rights, so 2 section(s) will be skipped and others may be incomplete. Continue anyway?",
      default_answer: true,
      timeout_secs: 60,
    },
    {
      id: "include_secrets",
      prompt:
        "Include secrets (Wi-Fi passwords, disk-encryption recovery keys, product keys) in a separate SECRETS folder? They are never put in the reports.",
      default_answer: true,
      timeout_secs: 60,
    },
  ],
  sections: [
    section("system_info", "System and operating system", "system"),
    section("cpu", "Processor", "hardware"),
    section("disks", "Disks, partitions and volumes", "storage"),
    section("encryption", "Disk encryption", "storage", "partial"),
    section("wifi", "Wi-Fi networks", "network", "partial"),
    section("drivers_backup", "Driver backup", "devices", "required"),
    section("system_features", "Windows features and capabilities", "system", "required"),
    section("installed_programs", "Installed programs", "software"),
    section("git", "Git", "developer"),
    section("browsers_chromium", "Chromium-based browsers", "browsers"),
    section("easy_to_lose_data", "Data that is easy to lose", "data"),
  ],
};

/** The report of a finished run over `plan`'s sections that were asked for. */
export function inventoryReport(
  folder: string,
  includeSecrets: boolean,
  ids: string[],
  cancelledAfter: number | null = null,
): InventoryReport {
  const chosen = INVENTORY_PLAN.sections.filter((s) => ids.length === 0 || ids.includes(s.id));
  const statusOf = (s: InventoryPlannedSection, position: number): InventoryStatus => {
    if (cancelledAfter !== null && position >= cancelledAfter) return "cancelled";
    if (!s.available) return "unavailable";
    return s.admin === "required" ? "skipped" : "ok";
  };
  const sections: InventorySection[] = chosen.map((s, position) => {
    const status = statusOf(s, position);
    const index = position + 1;
    return {
      index,
      id: s.id,
      title: s.title,
      group: s.group,
      status,
      reason:
        status === "skipped" ? "needs administrator rights, which this run does not have" : null,
      duration_ms: status === "ok" ? 1200 : 0,
      file: `sections/${String(index).padStart(2, "0")}_${s.id}.txt`,
      artifacts:
        s.id === "browsers_chromium" ? ["backup/bookmarks/Chrome_Default_Bookmarks.json"] : [],
      secret_files: s.id === "wifi" && includeSecrets ? ["SECRETS/wifi/passwords.txt"] : [],
    };
  });
  const count = (status: InventoryStatus) => sections.filter((s) => s.status === status).length;
  return {
    schema_version: 1,
    tool_version: "2.3.0",
    host: "ORBIT-PC",
    os: "windows",
    arch: "x86_64",
    elevated: false,
    include_secrets: includeSecrets,
    folder,
    started_at: "2026-11-29T20:00:00Z",
    started_at_unix: 1_795_982_400,
    finished_at: "2026-11-29T20:03:21Z",
    finished_at_unix: 1_795_982_601,
    duration_ms: 201_000,
    cancelled: cancelledAfter !== null,
    counts: {
      ok: count("ok"),
      partial: count("partial"),
      failed: count("failed"),
      timed_out: count("timed_out"),
      skipped: count("skipped"),
      unavailable: count("unavailable"),
      cancelled: count("cancelled"),
    },
    total_bytes: 48_213_504,
    sections,
  };
}
