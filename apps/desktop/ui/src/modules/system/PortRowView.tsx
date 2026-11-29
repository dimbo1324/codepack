import { ExternalLink, Lock, PlugZap } from "lucide-react";

import type { PortInfo, ProcessSample } from "@/api/types";
import { useT } from "@/i18n/useT";
import { targetOf } from "@/lib/processes";
import { canOpenInBrowser, formatEndpoint, isListening } from "@/lib/systemTables";
import { navigate } from "@/store/navigation";
import { openPortInBrowser, requestAction } from "@/store/processActions";
import { focusProcess } from "@/store/system";
import { Badge } from "@/ui/layout";

export const PORT_COLUMNS =
  "grid-cols-[56px_minmax(130px,1.2fr)_minmax(130px,1.2fr)_100px_62px_minmax(100px,1fr)_150px]";

interface PortRowViewProps {
  port: PortInfo;
  /** The owning process, when the list knows it. */
  owner: ProcessSample | undefined;
}

export function PortRowView({ port, owner }: PortRowViewProps) {
  const t = useT();
  const none = t("common.none");
  const local = formatEndpoint(port.local_address, port.local_port);

  return (
    <div role="row" data-testid="port-row" className={`data-row ${PORT_COLUMNS}`}>
      <span className="cell">
        <Badge tone={port.protocol === "tcp" ? "accent" : "neutral"}>
          {port.protocol.toUpperCase()}
        </Badge>
      </span>
      <span className="cell num">{local}</span>
      <span className="cell num text-fg-2">
        {formatEndpoint(port.remote_address, port.remote_port) || none}
      </span>
      <span className="cell num text-[length:var(--text-xs)] text-fg-2">{port.state ?? none}</span>
      <span className="cell num text-right">{port.pid ?? none}</span>
      <span className="cell">
        {port.pid !== null ? (
          <button
            type="button"
            className="max-w-full truncate text-accent underline-offset-2 hover:underline"
            title={t("system.jumpToProcess", { pid: port.pid })}
            onClick={() => {
              focusProcess(port.pid);
              navigate("system", "processes");
            }}
          >
            {port.process_name ?? t("system.unknown")}
          </button>
        ) : (
          <span className="text-fg-3">{port.process_name ?? t("system.unknown")}</span>
        )}
      </span>
      <span className="flex justify-end gap-1">
        {canOpenInBrowser(port) && (
          <button
            type="button"
            className="btn btn-ghost btn-sm btn-icon"
            title={t("system.port.open", { port: port.local_port })}
            aria-label={t("system.port.open", { port: port.local_port })}
            onClick={() => void openPortInBrowser(port.local_port)}
          >
            <ExternalLink className="size-3.5" aria-hidden />
          </button>
        )}
        {isListening(port) && port.pid !== null && <FreeButton port={port} owner={owner} />}
      </span>
    </div>
  );
}

function FreeButton({ port, owner }: PortRowViewProps) {
  const t = useT();
  const target = owner ? targetOf(owner) : null;
  const reason = !target
    ? t("system.port.ownerUnknown")
    : target.protection
      ? t(`system.protection.${target.protection}`)
      : null;
  const label = t("system.port.freeFor", { port: port.local_port, pid: port.pid ?? "" });

  return (
    <button
      type="button"
      className="btn btn-sm"
      aria-label={reason ? `${label}. ${reason}` : label}
      title={reason ?? label}
      disabled={reason !== null}
      onClick={() => {
        if (target) requestAction(target, "request_close", { port: port.local_port });
      }}
    >
      {reason ? (
        <Lock className="size-3" aria-hidden />
      ) : (
        <PlugZap className="size-3" aria-hidden />
      )}
      {t("system.port.free")}
    </button>
  );
}
