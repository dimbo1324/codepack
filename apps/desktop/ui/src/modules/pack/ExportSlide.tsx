import { Archive, FileText } from "lucide-react";

import { useT } from "@/i18n/useT";
import { type ExportMode, usePreferences } from "@/store/preferences";
import { Segmented } from "@/ui/controls";
import { Field } from "@/ui/layout";

import { ArchivePanel } from "./export/ArchivePanel";
import { SingleFilePanel } from "./export/SingleFilePanel";
import { RequireProject } from "./Gate";

export function ExportSlide() {
  const t = useT();
  const mode = usePreferences((state) => state.exportMode);
  const setMode = usePreferences((state) => state.setExportMode);

  return (
    <RequireProject>
      <div className="flex flex-col gap-4">
        <Field label={t("export.mode")} help="pack.output">
          <Segmented<ExportMode>
            label={t("export.mode")}
            value={mode}
            onChange={setMode}
            options={[
              { value: "archive", label: t("export.mode.archive"), icon: Archive },
              { value: "single", label: t("export.mode.single"), icon: FileText },
            ]}
          />
        </Field>
        {mode === "archive" ? <ArchivePanel /> : <SingleFilePanel />}
      </div>
    </RequireProject>
  );
}
