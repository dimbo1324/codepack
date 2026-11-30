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
        <Field label={t("onefile.format")} help="single.format">
          <Segmented<SingleFileFormat>
            label={t("onefile.format")}
            value={state.format}
            disabled={disabled}
            onChange={(value) => void setSingleFileFormat(value)}
            options={[
              { value: "md", label: t("onefile.format.md") },
              { value: "txt", label: t("onefile.format.txt") },
            ]}
          />
        </Field>
        <Field label={t("onefile.paths")} help="single.paths">
          <Segmented<PathStyle>
            label={t("onefile.paths")}
            value={state.pathStyle}
            disabled={disabled}
            onChange={setSingleFilePathStyle}
            options={[
              { value: "relative", label: t("onefile.paths.relative") },
              { value: "absolute", label: t("onefile.paths.absolute") },
            ]}
          />
        </Field>
        <Field label={t("onefile.safety")} help="single.safety">
          <Segmented<SafetyMode>
            label={t("onefile.safety")}
            value={state.safetyMode}
            disabled={disabled}
            onChange={setSingleFileSafety}
            options={(["full", "balanced", "safe"] as const).map((value) => ({
              value,
              label: t(`onefile.safety.${value}`),
            }))}
          />
        </Field>
        <Field label={t("onefile.scope")} help="single.scope">
          <Segmented<SingleFileScope>
            label={t("onefile.scope")}
            value={state.scope}
            disabled={disabled}
            onChange={setSingleFileScope}
            options={(["all", "uncommitted", "last_export"] as const).map((value) => ({
              value,
              label: t(`onefile.scope.${value}`),
            }))}
          />
        </Field>
        <Field label={t("onefile.split")} help="single.split" className="lg:col-span-2">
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
              })),
            ]}
          />
        </Field>
      </div>
      <Switch
        label={t("onefile.tree")}
        help="single.tree"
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
