import { Loader2, RefreshCw } from "lucide-react";

import { useT } from "@/i18n/useT";
import { formatUnixUtc } from "@/lib/format";
import { usePreferences } from "@/store/preferences";
import { AUTO_REFRESH_SECONDS, refreshSystem, type SystemPart, useSystem } from "@/store/system";
import { Switch } from "@/ui/controls";
import { HelpHint } from "@/ui/HelpHint";

export function SystemToolbar({ part }: { part: SystemPart }) {
  const t = useT();
  const loading = useSystem((state) => state.loading);
  const takenAt = useSystem((state) => state.takenAt);
  const auto = usePreferences((state) => state.systemAutoRefresh);
  const setAuto = usePreferences((state) => state.setSystemAutoRefresh);

  return (
    <div className="flex flex-wrap items-center gap-3">
      <HelpHint topic="system.safety" about={t("system.safety")} />
      <div className="ml-auto flex flex-wrap items-center gap-3">
        {takenAt !== null && (
          <span className="num text-[length:var(--text-2xs)] text-fg-3">
            {t("system.takenAt", { time: formatUnixUtc(takenAt) })}
          </span>
        )}
        <Switch
          label={t("system.autoRefresh", { seconds: AUTO_REFRESH_SECONDS })}
          checked={auto}
          help="system.autoRefresh"
          onChange={setAuto}
        />
        <button
          type="button"
          className="btn btn-sm"
          disabled={loading}
          onClick={() => void refreshSystem(part)}
        >
          {loading ? (
            <Loader2 className="spin size-3" aria-hidden />
          ) : (
            <RefreshCw className="size-3" aria-hidden />
          )}
          {loading ? t("system.refreshing") : t("system.refresh")}
        </button>
      </div>
    </div>
  );
}
