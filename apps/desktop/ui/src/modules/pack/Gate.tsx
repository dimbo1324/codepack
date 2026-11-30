import { FolderOpen, Package } from "lucide-react";
import type { ReactNode } from "react";

import { useT } from "@/i18n/useT";
import { navigate } from "@/store/navigation";
import { useArchiveRun } from "@/store/pack/archiveRun";
import { useSession } from "@/store/pack/session";
import { EmptyState } from "@/ui/layout";

/** Renders its children only once a project is open; otherwise says what is missing and
 * offers the way there, instead of a disabled card that leaves the user hunting. */
export function RequireProject({ children }: { children: ReactNode }) {
  const t = useT();
  const hasProject = useSession((state) => state.project !== null);
  if (hasProject) return <>{children}</>;
  return (
    <EmptyState
      icon={FolderOpen}
      title={t("shell.noProject")}
      text={t("shell.locked.project")}
      action={
        <button
          type="button"
          className="btn btn-primary"
          onClick={() => navigate("pack", "project")}
        >
          {t("shell.goToProject")}
        </button>
      }
    />
  );
}

export function RequireExport({ children }: { children: ReactNode }) {
  const t = useT();
  const hasResult = useArchiveRun((state) => state.result !== null);
  if (hasResult) return <>{children}</>;
  return (
    <EmptyState
      icon={Package}
      title={t("result.none")}
      text={t("result.noneText")}
      action={
        <button
          type="button"
          className="btn btn-primary"
          onClick={() => navigate("pack", "export")}
        >
          {t("shell.goToExport")}
        </button>
      }
    />
  );
}

export function Lede({ children, actions }: { children: ReactNode; actions?: ReactNode }) {
  return (
    <div className="flex flex-wrap items-start justify-between gap-3">
      <p className="lede">{children}</p>
      {actions && <div className="flex shrink-0 items-center gap-2">{actions}</div>}
    </div>
  );
}

/** The row of buttons at the top of a slide that has them; a slide's explanation is the
 * question mark in its header, not a paragraph here. */
export function SlideActions({ children }: { children: ReactNode }) {
  return <div className="flex flex-wrap items-center justify-end gap-2">{children}</div>;
}
