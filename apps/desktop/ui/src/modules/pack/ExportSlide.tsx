import { Archive, FileText } from "lucide-react";

import { useT } from "@/i18n/useT";
import { type ExportMode, usePreferences } from "@/store/preferences";
import { Segmented } from "@/ui/controls";

import { ArchivePanel } from "./export/ArchivePanel";
import { SingleFilePanel } from "./export/SingleFilePanel";
import { Lede, RequireProject } from "./Gate";

export function ExportSlide() {
  const t = useT();
  const mode = usePreferences((state) => state.exportMode);
  const setMode = usePreferences((state) => state.setExportMode);

  return (
    <RequireProject>
      <div className="flex flex-col gap-4">
        <Lede>{t("export.lede")}</Lede>
        <Segmented<ExportMode>
          label={t("export.mode")}
          value={mode}
          onChange={setMode}
          showHint
          options={[
            {
              value: "archive",
              label: t("export.mode.archive"),
              hint: t("export.mode.archive.hint"),
              icon: Archive,
            },
            {
              value: "single",
              label: t("export.mode.single"),
              hint: t("export.mode.single.hint"),
              icon: FileText,
            },
          ]}
        />
        {mode === "archive" ? <ArchivePanel /> : <SingleFilePanel />}
      </div>
    </RequireProject>
  );
}
