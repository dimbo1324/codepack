import { HardDrive, Loader2, RefreshCw, Search } from "lucide-react";
import { useEffect } from "react";

import { useLanguage, useT } from "@/i18n/useT";
import { formatBytes, formatPercent, percent } from "@/lib/format";
import { useSlideActive } from "@/modules/slideContext";
import { loadVolumes, scanFolder, useDisk } from "@/store/disk";
import { navigate } from "@/store/navigation";
import { EmptyState, Panel, ProgressBar } from "@/ui/layout";
import { RevealButton } from "@/ui/RevealButton";

import { ReadOnlyNote } from "./ScanStatus";

export function VolumesSlide() {
  const t = useT();
  const language = useLanguage();
  const active = useSlideActive();
  const volumes = useDisk((state) => state.volumes);
  const loading = useDisk((state) => state.volumesLoading);
  const loaded = useDisk((state) => state.volumesLoaded);
  const running = useDisk((state) => state.running);

  useEffect(() => {
    if (active && !loaded) void loadVolumes();
  }, [active, loaded]);

  const scan = (root: string) => {
    void scanFolder(root);
    navigate("disk", "scan");
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <ReadOnlyNote />
        <button
          type="button"
          className="btn btn-sm"
          disabled={loading}
          onClick={() => void loadVolumes()}
        >
          {loading ? (
            <Loader2 className="spin size-3" aria-hidden />
          ) : (
            <RefreshCw className="size-3" aria-hidden />
          )}
          {t("common.refresh")}
        </button>
      </div>
      {volumes.length === 0 ? (
        <Panel>
          <EmptyState
            icon={HardDrive}
            title={loaded ? t("disk.volumes.none") : t("disk.volumes.loading")}
          />
        </Panel>
      ) : (
        <ul className="grid gap-3 lg:grid-cols-2">
          {volumes.map((volume) => {
            const used = Math.max(0, volume.total_bytes - volume.available_bytes);
            const share = percent(used, volume.total_bytes);
            return (
              <li key={volume.mount_point} className="panel" data-testid="volume">
                <div className="panel-body">
                  <div className="flex items-center gap-2">
                    <HardDrive className="size-4 shrink-0 text-accent" aria-hidden />
                    <span className="num selectable min-w-0 flex-1 truncate font-semibold">
                      {volume.mount_point}
                    </span>
                    {volume.file_system && <span className="badge">{volume.file_system}</span>}
                    <RevealButton path={volume.mount_point} />
                  </div>
                  <ProgressBar
                    value={share}
                    label={t("disk.volumes.usedOf", { volume: volume.mount_point })}
                  />
                  <p className="num text-[length:var(--text-xs)] text-fg-2">
                    {t("disk.volumes.summary", {
                      used: formatBytes(used, language),
                      total: formatBytes(volume.total_bytes, language),
                      free: formatBytes(volume.available_bytes, language),
                      share: formatPercent(share, language),
                    })}
                  </p>
                  <button
                    type="button"
                    className="btn btn-sm self-start"
                    disabled={running}
                    onClick={() => scan(volume.mount_point)}
                  >
                    <Search className="size-3" aria-hidden />
                    {t("disk.volumes.scan")}
                  </button>
                </div>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
