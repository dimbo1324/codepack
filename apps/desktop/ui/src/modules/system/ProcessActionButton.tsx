import { Lock, MoreHorizontal } from "lucide-react";

import { useT } from "@/i18n/useT";
import type { ProcessTarget } from "@/lib/processes";
import { openProcessMenu } from "@/store/processActions";

/** Opens the action menu for one process. A protected one shows a lock; its menu still
 * opens, to say why nothing in it can be used. */
export function ProcessActionButton({ target }: { target: ProcessTarget }) {
  const t = useT();
  const params = { name: target.name, pid: target.pid };
  const label = target.protection
    ? `${t("system.menu.openProtected", params)} ${t(`system.protection.${target.protection}`)}`
    : t("system.menu.open", params);
  return (
    <button
      type="button"
      className="btn btn-ghost btn-sm btn-icon"
      aria-haspopup="menu"
      aria-label={label}
      title={label}
      onClick={(event) => openProcessMenu(target, event.currentTarget.getBoundingClientRect())}
    >
      {target.protection ? (
        <Lock className="size-3.5 text-fg-3" aria-hidden />
      ) : (
        <MoreHorizontal className="size-3.5" aria-hidden />
      )}
    </button>
  );
}
