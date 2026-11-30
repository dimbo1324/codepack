import { Monitor, Moon, Sun } from "lucide-react";

import type { Config, Language, ThemePreference } from "@/api/types";
import { LANGUAGES } from "@/i18n/translate";
import { useT } from "@/i18n/useT";
import { ZOOM_MAX, ZOOM_MIN, ZOOM_STEP } from "@/lib/zoomMath";
import { chooseLanguage, chooseTheme } from "@/store/appearance";
import { updateConfig } from "@/store/pack/session";
import { usePreferences } from "@/store/preferences";
import { reportError } from "@/store/toasts";
import { resetZoom, setZoom, useZoom } from "@/store/zoom";
import { Segmented, Switch } from "@/ui/controls";
import { Field, Panel } from "@/ui/layout";

const PERCENT = 100;

export function ApplicationPanel({ config }: { config: Config }) {
  const t = useT();
  const theme = usePreferences((state) => state.theme);
  const language = usePreferences((state) => state.language);
  const zoom = useZoom((state) => state.current);
  const auto = useZoom((state) => state.auto);

  const onZoom = (factor: number) => {
    updateConfig({ ui_zoom: factor, ui_zoom_auto: false });
    void setZoom(factor).catch((error: unknown) => reportError("settings.applyFailed", error));
  };

  const onZoomAuto = () => {
    void resetZoom()
      .then(() => updateConfig({ ui_zoom: useZoom.getState().current, ui_zoom_auto: true }))
      .catch((error: unknown) => reportError("settings.applyFailed", error));
  };

  return (
    <Panel title={t("settings.group.application")}>
      <div className="grid gap-4 sm:grid-cols-2">
        <Field label={t("shell.theme")}>
          <Segmented<ThemePreference>
            label={t("shell.theme")}
            value={theme}
            onChange={chooseTheme}
            options={[
              { value: "light", label: t("shell.theme.light"), icon: Sun },
              { value: "dark", label: t("shell.theme.dark"), icon: Moon },
              { value: "system", label: t("shell.theme.system"), icon: Monitor },
            ]}
          />
        </Field>
        <Field label={t("shell.language")}>
          <Segmented<Language>
            label={t("shell.language")}
            value={language}
            onChange={chooseLanguage}
            options={LANGUAGES.map((entry) => ({ value: entry.code, label: entry.label }))}
          />
        </Field>
      </div>
      <Field
        label={t("settings.uiZoom")}
        hint={auto ? t("settings.uiZoom.autoNow") : t("settings.uiZoom.hint")}
      >
        <div className="flex items-center gap-3">
          <input
            type="range"
            aria-label={t("settings.uiZoom")}
            min={ZOOM_MIN}
            max={ZOOM_MAX}
            step={ZOOM_STEP}
            value={zoom}
            onChange={(event) => onZoom(Number(event.target.value))}
            className="w-56 accent-[var(--accent)]"
          />
          <span className="num w-12 text-[length:var(--text-sm)]">
            {Math.round(zoom * PERCENT)}%
          </span>
          <button type="button" className="btn btn-sm" onClick={onZoomAuto} disabled={auto}>
            {t("settings.uiZoom.auto")}
          </button>
        </div>
      </Field>
      <Field label={t("settings.artifactLanguage")} hint={t("settings.artifactLanguage.hint")}>
        <Segmented<Language>
          label={t("settings.artifactLanguage")}
          size="sm"
          value={config.artifact_language === "ru" ? "ru" : "en"}
          onChange={(value) => updateConfig({ artifact_language: value })}
          options={LANGUAGES.map((entry) => ({ value: entry.code, label: entry.label }))}
        />
      </Field>
      <Switch
        label={t("settings.logVerbose")}
        hint={t("settings.logVerbose.hint")}
        checked={config.log_verbose}
        onChange={(checked) => updateConfig({ log_verbose: checked })}
      />
      <Switch
        label={t("settings.openFolderAfterSave")}
        hint={t("settings.openFolderAfterSave.hint")}
        checked={config.open_folder_after_save}
        onChange={(checked) => updateConfig({ open_folder_after_save: checked })}
      />
    </Panel>
  );
}
