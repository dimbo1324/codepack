import type { PathStyle, SafetyMode, SingleFileFormat, SingleFileScope } from "@/api/types";
import { useT } from "@/i18n/useT";
import { SPLIT_PRESETS } from "@/lib/singleFile";
import {
  setSingleFileFormat,
  setSingleFilePathStyle,
  setSingleFileSafety,
  setSingleFileScope,
  setSingleFileSplit,
  setSingleFileTree,
  useSingleFile,
} from "@/store/pack/singleFileRun";
import { Segmented, Switch } from "@/ui/controls";
import { Callout, Field } from "@/ui/layout";

const SPLIT_OFF = "off";

export function SingleFileOptionsFields() {
  const t = useT();
  const state = useSingleFile();
  const disabled = state.running;

  return (
    <>
      <div className="grid gap-4 lg:grid-cols-3">
        <Field label={t("onefile.format")}>
          <Segmented<SingleFileFormat>
            label={t("onefile.format")}
            value={state.format}
            showHint
            disabled={disabled}
            onChange={(value) => void setSingleFileFormat(value)}
            options={[
              { value: "md", label: t("onefile.format.md"), hint: t("onefile.format.md.hint") },
              { value: "txt", label: t("onefile.format.txt"), hint: t("onefile.format.txt.hint") },
            ]}
          />
        </Field>
        <Field label={t("onefile.paths")}>
          <Segmented<PathStyle>
            label={t("onefile.paths")}
            value={state.pathStyle}
            showHint
            disabled={disabled}
            onChange={setSingleFilePathStyle}
            options={[
              {
                value: "relative",
                label: t("onefile.paths.relative"),
                hint: t("onefile.paths.relative.hint"),
              },
              {
                value: "absolute",
                label: t("onefile.paths.absolute"),
                hint: t("onefile.paths.absolute.hint"),
              },
            ]}
          />
        </Field>
        <Field label={t("onefile.safety")}>
          <Segmented<SafetyMode>
            label={t("onefile.safety")}
            value={state.safetyMode}
            showHint
            disabled={disabled}
            onChange={setSingleFileSafety}
            options={(["full", "balanced", "safe"] as const).map((value) => ({
              value,
              label: t(`onefile.safety.${value}`),
              hint: t(`onefile.safety.${value}.hint`),
            }))}
          />
        </Field>
        <Field label={t("onefile.scope")}>
          <Segmented<SingleFileScope>
            label={t("onefile.scope")}
            value={state.scope}
            showHint
            disabled={disabled}
            onChange={setSingleFileScope}
            options={(["all", "uncommitted", "last_export"] as const).map((value) => ({
              value,
              label: t(`onefile.scope.${value}`),
              hint: t(`onefile.scope.${value}.hint`),
            }))}
          />
        </Field>
        <Field label={t("onefile.split")} hint={t("onefile.split.hint")} className="lg:col-span-2">
          <Segmented<string>
            label={t("onefile.split")}
            value={state.splitMaxTokens === null ? SPLIT_OFF : String(state.splitMaxTokens)}
            disabled={disabled}
            onChange={(value) => setSingleFileSplit(value === SPLIT_OFF ? null : Number(value))}
            options={[
              { value: SPLIT_OFF, label: t("onefile.split.off") },
              ...SPLIT_PRESETS.map((preset) => ({
                value: String(preset.tokens),
                label: preset.label,
                hint: t("onefile.split.preset", { size: preset.label }),
              })),
            ]}
          />
        </Field>
      </div>
      <Switch
        label={t("onefile.tree")}
        hint={t("onefile.tree.hint")}
        checked={state.includeTree}
        disabled={disabled}
        onChange={setSingleFileTree}
      />
      {state.safetyMode === "full" && (
        <Callout tone="warning">{t("onefile.safety.fullWarning")}</Callout>
      )}
    </>
  );
}
