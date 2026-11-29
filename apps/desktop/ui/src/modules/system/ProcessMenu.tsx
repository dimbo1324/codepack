import { Lock } from "lucide-react";

import { useT } from "@/i18n/useT";
import { findManaged, menuActions, processKey } from "@/lib/processes";
import { closeProcessMenu, requestAction, useProcessActions } from "@/store/processActions";
import { useSystem } from "@/store/system";
import { Menu, type MenuItem } from "@/ui/Menu";

export function ProcessMenu() {
  const t = useT();
  const menu = useProcessActions((state) => state.menu);
  const closing = useProcessActions((state) => state.closing);
  const managed = useSystem((state) => state.managed);
  if (!menu) return null;
  const { target, anchor } = menu;
  const waiting = closing[processKey(target.pid, target.startedAtMs)] !== undefined;

  const items: MenuItem[] = menuActions(findManaged(managed, target)).map((action) => ({
    id: action,
    label: t(`system.action.${action}`),
    disabled: target.protection !== null || (action === "request_close" && waiting),
    danger: action === "kill" || action === "kill_tree",
    separated: action === "request_close",
    // Queued before the menu closes, so the lists stay held from one to the other.
    onSelect: () => {
      requestAction(target, action);
      closeProcessMenu();
    },
  }));

  return (
    <Menu
      label={t("system.menu.open", { name: target.name, pid: target.pid })}
      closeLabel={t("system.menu.close")}
      anchor={anchor}
      items={items}
      onClose={closeProcessMenu}
      header={
        <>
          <p className="truncate text-[length:var(--text-sm)] font-semibold">{target.name}</p>
          <p className="num text-[length:var(--text-2xs)] text-fg-3">PID {target.pid}</p>
          {target.protection && (
            <p className="mt-1 flex items-start gap-1.5 text-[length:var(--text-xs)] text-warning">
              <Lock className="mt-0.5 size-3 shrink-0" aria-hidden />
              {t(`system.protection.${target.protection}`)}
            </p>
          )}
        </>
      }
    />
  );
}
