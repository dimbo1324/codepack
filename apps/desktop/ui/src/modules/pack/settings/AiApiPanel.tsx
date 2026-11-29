import { useEffect, useState } from "react";

import { aiApiClearKey, aiApiStatus, aiApiStoreKey } from "@/api/client";
import type { AiApiStatus, Config } from "@/api/types";
import { useT } from "@/i18n/useT";
import { setAiStatus } from "@/store/pack/aiRun";
import { updateConfig } from "@/store/pack/session";
import { pushToast, reportError } from "@/store/toasts";
import { Switch } from "@/ui/controls";
import { Callout, Field, Panel } from "@/ui/layout";

/** The key is the one value on this slide that is not part of `Config`: settings are a
 * file people share, so the key goes to the OS credential store and never comes back. */
export function AiApiPanel({ config }: { config: Config }) {
  const t = useT();
  const [status, setStatus] = useState<AiApiStatus | null>(null);
  const [draft, setDraft] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let live = true;
    aiApiStatus()
      .then((loaded) => live && setStatus(loaded))
      .catch((error: unknown) => reportError("settings.ai.statusFailed", error));
    return () => {
      live = false;
    };
  }, []);

  const apply = (next: AiApiStatus) => {
    setStatus(next);
    setAiStatus(next);
  };

  const storeKey = async () => {
    setBusy(true);
    try {
      apply(await aiApiStoreKey(draft));
      // Cleared at once: a key left in an input stays in memory and in screenshots.
      setDraft("");
      pushToast("success", "settings.ai.keyStored");
    } catch (error) {
      reportError("settings.ai.keyFailed", error);
    } finally {
      setBusy(false);
    }
  };

  const clearKey = async () => {
    setBusy(true);
    try {
      apply(await aiApiClearKey());
      pushToast("success", "settings.ai.keyCleared");
    } catch (error) {
      reportError("settings.ai.keyFailed", error);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Panel title={t("settings.group.ai")} subtitle={t("settings.group.ai.lede")}>
      <Switch
        label={t("settings.ai.enabled")}
        hint={t("settings.ai.enabled.hint")}
        checked={config.ai_api_enabled}
        onChange={(checked) => updateConfig({ ai_api_enabled: checked })}
      />
      {status && (
        <div className="grid gap-4 sm:grid-cols-2">
          <Field
            label={t("settings.ai.model")}
            hint={t("settings.ai.model.hint")}
            htmlFor="ai-model"
          >
            <select
              id="ai-model"
              className="select"
              value={config.ai_api_model}
              onChange={(event) => updateConfig({ ai_api_model: event.target.value })}
            >
              <option value="">{t("settings.ai.model.default")}</option>
              {status.known_models.map((model) => (
                <option key={model.id} value={model.id}>
                  {model.display_name}
                </option>
              ))}
            </select>
          </Field>
          <Field label={t("settings.ai.key")} hint={t("settings.ai.key.hint")} htmlFor="ai-key">
            <div className="flex gap-2">
              <input
                id="ai-key"
                type="password"
                autoComplete="off"
                className="input"
                value={draft}
                onChange={(event) => setDraft(event.target.value)}
                placeholder={
                  status.key_stored ? t("settings.ai.key.stored") : t("settings.ai.key.placeholder")
                }
              />
              <button
                type="button"
                className="btn"
                disabled={busy || draft.trim() === ""}
                onClick={() => void storeKey()}
              >
                {t("settings.ai.key.save")}
              </button>
              {status.key_stored && (
                <button
                  type="button"
                  className="btn"
                  disabled={busy}
                  onClick={() => void clearKey()}
                >
                  {t("settings.ai.key.clear")}
                </button>
              )}
            </div>
          </Field>
        </div>
      )}
      <Field
        label={t("settings.ai.question")}
        hint={t("settings.ai.question.hint")}
        htmlFor="ai-question"
      >
        <input
          id="ai-question"
          className="input"
          value={config.ai_api_question}
          onChange={(event) => updateConfig({ ai_api_question: event.target.value })}
        />
      </Field>
      <Callout tone="warning">{t("settings.ai.warning")}</Callout>
    </Panel>
  );
}
