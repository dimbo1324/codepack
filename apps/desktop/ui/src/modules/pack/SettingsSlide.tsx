import { ArrowRight, Save } from "lucide-react";
import { type ChangeEvent, useState } from "react";

import { applyPreset, applyProfile, saveGlobalSettings } from "@/api/client";
import type { Config } from "@/api/types";
import { presetLabel, profileLabel } from "@/i18n/enums";
import { presetTopicId, profileTopicId } from "@/i18n/help/topics";
import { useT } from "@/i18n/useT";
import { navigate } from "@/store/navigation";
import { replaceConfig, setWatch, updateConfig, useSession } from "@/store/pack/session";
import { useShell } from "@/store/shell";
import { pushToast, reportError } from "@/store/toasts";
import { HelpHint } from "@/ui/HelpHint";
import { Segmented, Switch } from "@/ui/controls";
import { Field, Panel } from "@/ui/layout";

import { SlideActions } from "./Gate";
import { AiApiPanel } from "./settings/AiApiPanel";
import { ApplicationPanel } from "./settings/ApplicationPanel";
import { TransferPanel } from "./settings/TransferPanel";

type DiffMode = "all" | "last_export" | "git_ref" | "uncommitted";

export function SettingsSlide() {
  const t = useT();
  const config = useSession((state) => state.config);
  const hasProject = useSession((state) => state.project !== null);
  const watchActive = useSession((state) => state.watchActive);
  const appInfo = useShell((state) => state.appInfo);
  const [preset, setPreset] = useState("");
  const [saving, setSaving] = useState(false);

  if (!config) return null;

  // The select is controlled by state, so a rejected apply simply leaves the previous
  // value showing — the screen never claims a profile the export will not use.
  const onPreset = async (event: ChangeEvent<HTMLSelectElement>) => {
    const name = event.target.value;
    setPreset(name);
    if (!name) return;
    try {
      replaceConfig(await applyPreset(config, name));
    } catch (error) {
      setPreset("");
      reportError("settings.applyFailed", error);
    }
  };

  const onProfile = async (event: ChangeEvent<HTMLSelectElement>) => {
    try {
      replaceConfig(await applyProfile(config, event.target.value));
    } catch (error) {
      reportError("settings.applyFailed", error);
    }
  };

  const save = async (current: Config) => {
    setSaving(true);
    try {
      await saveGlobalSettings(current);
      pushToast("success", "settings.saved");
    } catch (error) {
      reportError("settings.saveFailed", error);
    } finally {
      setSaving(false);
    }
  };

  const diffModes: { value: DiffMode; label: string }[] = [
    { value: "all", label: t("settings.diffMode.all") },
    { value: "last_export", label: t("settings.diffMode.lastExport") },
    { value: "git_ref", label: t("settings.diffMode.gitRef") },
    { value: "uncommitted", label: t("settings.diffMode.uncommitted") },
  ];
  const profileTopic = profileTopicId(config.export_profile);
  const presetTopic = presetTopicId(preset);

  return (
    <div className="flex flex-col gap-4">
      <SlideActions>
        <button type="button" className="btn" disabled={saving} onClick={() => void save(config)}>
          <Save className="size-3.5" aria-hidden />
          {t("settings.save")}
        </button>
        <HelpHint topic="settings.save" about={t("settings.save")} />
        {hasProject && (
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => navigate("pack", "security")}
          >
            {t("settings.continue")}
            <ArrowRight className="size-3.5" aria-hidden />
          </button>
        )}
      </SlideActions>

      <Panel title={t("settings.group.export")}>
        <div className="grid gap-4 sm:grid-cols-2">
          <Field label={t("settings.profile")} help="pack.profile" htmlFor="profile">
            <div className="flex items-center gap-2">
              <select
                id="profile"
                className="select"
                value={config.export_profile}
                onChange={(event) => void onProfile(event)}
              >
                {appInfo?.profiles.map((profile) => (
                  <option key={profile.key} value={profile.key}>
                    {profileLabel(t, profile.key)}
                  </option>
                ))}
              </select>
              {profileTopic && (
                <HelpHint topic={profileTopic} about={profileLabel(t, config.export_profile)} />
              )}
            </div>
          </Field>
          <Field label={t("settings.preset")} help="pack.preset" htmlFor="preset">
            <div className="flex items-center gap-2">
              <select
                id="preset"
                className="select"
                value={preset}
                onChange={(event) => void onPreset(event)}
              >
                <option value="">{t("settings.preset.none")}</option>
                {appInfo?.presets.map((entry) => (
                  <option key={entry.name} value={entry.name}>
                    {presetLabel(t, entry.name)}
                  </option>
                ))}
              </select>
              {presetTopic && <HelpHint topic={presetTopic} about={presetLabel(t, preset)} />}
            </div>
          </Field>
        </div>
        <Field label={t("settings.diffMode")} help="settings.diffMode">
          <Segmented<DiffMode>
            label={t("settings.diffMode")}
            value={(config.diff_export_mode as DiffMode) ?? "all"}
            options={diffModes}
            onChange={(value) => updateConfig({ diff_export_mode: value })}
          />
        </Field>
        {config.diff_export_mode === "git_ref" && (
          <div className="grid gap-4 sm:grid-cols-2">
            <Field label={t("settings.diffBaseRef")} help="settings.diffRefs" htmlFor="base-ref">
              <input
                id="base-ref"
                className="input num"
                value={config.diff_base_ref}
                onChange={(event) => updateConfig({ diff_base_ref: event.target.value })}
              />
            </Field>
            <Field
              label={t("settings.diffTargetRef")}
              help="settings.diffRefs"
              htmlFor="target-ref"
            >
              <input
                id="target-ref"
                className="input num"
                value={config.diff_target_ref}
                onChange={(event) => updateConfig({ diff_target_ref: event.target.value })}
              />
            </Field>
          </div>
        )}
      </Panel>

      <Panel title={t("settings.group.content")}>
        <Switch
          label={t("settings.redactSecrets")}
          help="settings.redactSecrets"
          checked={config.redact_secrets}
          onChange={(checked) => updateConfig({ redact_secrets: checked })}
        />
        <Switch
          label={t("settings.redactionLabels")}
          help="settings.redactionLabels"
          checked={config.redaction_labels}
          onChange={(checked) => updateConfig({ redaction_labels: checked })}
        />
        <Switch
          label={t("settings.strictChecksums")}
          help="settings.strictChecksums"
          checked={config.strict_token_checksums}
          onChange={(checked) => updateConfig({ strict_token_checksums: checked })}
        />
        <Switch
          label={t("settings.includeGitPatch")}
          help="settings.includeGitPatch"
          checked={config.include_git_patch}
          onChange={(checked) => updateConfig({ include_git_patch: checked })}
        />
        <Switch
          label={t("settings.keepStaging")}
          help="settings.keepStaging"
          checked={config.keep_staging_folder}
          onChange={(checked) => updateConfig({ keep_staging_folder: checked })}
        />
        <Field label={t("settings.tokenBudget")} help="settings.tokenBudget" htmlFor="budget">
          <div className="flex items-center gap-2">
            <input
              id="budget"
              type="number"
              min={0}
              step={1000}
              className="input num max-w-48"
              value={config.token_budget}
              onChange={(event) =>
                updateConfig({
                  token_budget: Math.max(0, Math.trunc(Number(event.target.value) || 0)),
                })
              }
            />
            {config.token_budget === 0 && (
              <span className="badge">{t("settings.tokenBudget.unlimited")}</span>
            )}
          </div>
        </Field>
        <Field
          label={t("settings.developerContext")}
          help="settings.developerContext"
          htmlFor="dev-context"
        >
          <textarea
            id="dev-context"
            rows={3}
            className="textarea"
            value={config.developer_context}
            onChange={(event) => updateConfig({ developer_context: event.target.value })}
          />
        </Field>
      </Panel>

      <Panel title={t("settings.group.workflow")}>
        <Switch
          label={t("settings.watch")}
          help="settings.watch"
          hint={hasProject ? undefined : t("shell.locked.project")}
          checked={watchActive}
          disabled={!hasProject}
          onChange={(checked) => void setWatch(checked)}
        />
        <Switch
          label={t("settings.watchClipboard")}
          help="settings.watchClipboard"
          checked={config.watch_clipboard_auto_update}
          onChange={(checked) => updateConfig({ watch_clipboard_auto_update: checked })}
        />
      </Panel>

      <ApplicationPanel config={config} />
      <AiApiPanel config={config} />
      <TransferPanel />
    </div>
  );
}
