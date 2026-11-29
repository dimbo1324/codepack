import { Download, Upload } from "lucide-react";
import { useState } from "react";

import {
  exportGlobalSettings,
  importGlobalSettings,
  pickSettingsDestination,
  pickSettingsSource,
} from "@/api/client";
import { useT } from "@/i18n/useT";
import { chooseLanguage, chooseTheme } from "@/store/appearance";
import { replaceConfig } from "@/store/pack/session";
import { pushToast, reportError } from "@/store/toasts";
import { Panel } from "@/ui/layout";

/** Acts on the *saved* settings, not the unsaved session: a shared file that does not
 * match what this machine actually does would make exports incomparable. */
export function TransferPanel() {
  const t = useT();
  const [busy, setBusy] = useState(false);

  const exportSettings = async () => {
    const path = await pickSettingsDestination();
    if (path === null) return;
    setBusy(true);
    try {
      const withoutLastFolder = await exportGlobalSettings(path);
      pushToast(
        "success",
        withoutLastFolder ? "settings.exported.withoutLastFolder" : "settings.exported",
      );
    } catch (error) {
      reportError("settings.exportFailed", error);
    } finally {
      setBusy(false);
    }
  };

  const importSettings = async () => {
    const path = await pickSettingsSource();
    if (path === null) return;
    setBusy(true);
    try {
      const imported = await importGlobalSettings(path);
      replaceConfig(imported);
      chooseTheme(imported.theme);
      chooseLanguage(imported.language);
      pushToast("success", "settings.imported");
    } catch (error) {
      reportError("settings.importFailed", error);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Panel title={t("settings.group.transfer")}>
      <p className="text-[length:var(--text-sm)] text-fg-3">{t("settings.transfer.hint")}</p>
      <div className="flex flex-wrap gap-2">
        <button type="button" className="btn" disabled={busy} onClick={() => void exportSettings()}>
          <Upload className="size-3.5" aria-hidden />
          {t("settings.transfer.export")}
        </button>
        <button type="button" className="btn" disabled={busy} onClick={() => void importSettings()}>
          <Download className="size-3.5" aria-hidden />
          {t("settings.transfer.import")}
        </button>
      </div>
    </Panel>
  );
}
