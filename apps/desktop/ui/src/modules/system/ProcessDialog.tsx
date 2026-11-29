import { useT } from "@/i18n/useT";
import type { ProcessTarget } from "@/lib/processes";
import { risksUnsavedData } from "@/lib/processes";
import {
  cancelPending,
  confirmPending,
  type PendingRequest,
  useProcessActions,
} from "@/store/processActions";
import { ConfirmDialog } from "@/ui/Dialog";
import { Callout } from "@/ui/layout";

const CHILD_PREVIEW_LIMIT = 8;

export function ProcessDialog() {
  const pending = useProcessActions((state) => state.queue[0]);
  // Keyed by request so a following dialog starts fresh, with focus back on Cancel.
  return pending ? <RequestDialog key={pending.id} request={pending} /> : null;
}

function RequestDialog({ request }: { request: PendingRequest }) {
  const t = useT();
  const { target, port } = request;
  const action = request.kind === "escalate" ? "kill" : request.action;
  const params = { name: target.name, pid: target.pid, port: port ?? "" };

  let title = t(`system.confirm.title.${action}`, params);
  let explanation = t(`system.confirm.text.${action}`, params);
  if (request.kind === "escalate") {
    title = t("system.confirm.title.kill", params);
    explanation = t(`system.escalate.${request.reason}`, params);
  } else if (port !== null) {
    title = t("system.confirm.title.freePort", params);
    explanation = t("system.confirm.text.freePort", params);
  }

  return (
    <ConfirmDialog
      title={title}
      confirmLabel={t(`system.action.${action}`)}
      cancelLabel={t("common.cancel")}
      danger={action === "kill" || action === "kill_tree"}
      onConfirm={confirmPending}
      onCancel={cancelPending}
    >
      <p className="text-[length:var(--text-sm)]">{explanation}</p>
      <ProcessFacts target={target} />
      {request.kind === "confirm" && request.action === "kill_tree" && (
        <ChildList items={request.children} />
      )}
      {risksUnsavedData(action) && <Callout tone="warning">{t("system.confirm.unsaved")}</Callout>}
    </ConfirmDialog>
  );
}

function ProcessFacts({ target }: { target: ProcessTarget }) {
  const t = useT();
  const facts = [
    [t("system.column.name"), target.name],
    [t("system.column.pid"), String(target.pid)],
    [t("system.column.exe_path"), target.exePath ?? t("system.confirm.noPath")],
  ] as const;
  return (
    <dl className="grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1 text-[length:var(--text-sm)]">
      {facts.map(([label, value]) => (
        <div key={label} className="contents">
          <dt className="text-fg-3">{label}</dt>
          <dd className="num selectable min-w-0 break-all">{value}</dd>
        </div>
      ))}
    </dl>
  );
}

function ChildList({ items }: { items: readonly ProcessTarget[] }) {
  const t = useT();
  const shown = items.slice(0, CHILD_PREVIEW_LIMIT);
  return (
    <div className="flex flex-col gap-1 text-[length:var(--text-xs)] text-fg-2">
      <p>{t("system.confirm.children", { count: items.length })}</p>
      {shown.length > 0 && (
        <ul className="num">
          {shown.map((child) => (
            <li key={child.pid}>
              {child.name} · PID {child.pid}
            </li>
          ))}
          {items.length > shown.length && (
            <li>{t("system.confirm.moreChildren", { count: items.length - shown.length })}</li>
          )}
        </ul>
      )}
    </div>
  );
}
