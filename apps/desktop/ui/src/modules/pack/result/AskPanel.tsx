import { Copy, Send } from "lucide-react";
import { useEffect } from "react";

import { useLanguage, useT } from "@/i18n/useT";
import { copyText } from "@/lib/clipboard";
import { formatCount } from "@/lib/format";
import { baseName } from "@/lib/paths";
import { navigate } from "@/store/navigation";
import {
  loadAiPlan,
  refreshAiStatus,
  sendAiQuestion,
  setAiDraft,
  useAiRun,
} from "@/store/pack/aiRun";
import { pushToast } from "@/store/toasts";
import { Callout, Field, Panel } from "@/ui/layout";

export function AskPanel({ resultPath }: { resultPath: string }) {
  const t = useT();
  const language = useLanguage();
  const ai = useAiRun();

  useEffect(() => {
    void refreshAiStatus();
  }, []);

  if (!ai.status) return null;
  const plan = ai.plan;

  const copyAnswer = async () => {
    if (!ai.answer) return;
    const copied = await copyText(ai.answer.text);
    pushToast(copied ? "success" : "danger", copied ? "common.copied" : "common.copyFailed");
  };

  const openSettings = (
    <button type="button" className="btn btn-sm w-fit" onClick={() => navigate("pack", "settings")}>
      {t("result.ask.openSettings")}
    </button>
  );

  return (
    <Panel title={t("result.ask")} subtitle={t("result.ask.lede")}>
      {!ai.status.enabled ? (
        <>
          <Callout>{t("result.ask.disabled")}</Callout>
          {openSettings}
        </>
      ) : !ai.status.key_stored ? (
        <>
          <Callout tone="warning">{t("result.ask.noKey")}</Callout>
          {openSettings}
        </>
      ) : (
        <>
          <div className="flex flex-wrap items-end gap-3">
            <Field label={t("result.ask.model")} htmlFor="ask-model" className="w-52">
              <select
                id="ask-model"
                className="select"
                value={ai.model}
                onChange={(event) => setAiDraft({ model: event.target.value })}
              >
                <option value="">{t("settings.ai.model.default")}</option>
                {ai.status.known_models.map((model) => (
                  <option key={model.id} value={model.id}>
                    {model.display_name}
                  </option>
                ))}
              </select>
            </Field>
            <Field
              label={t("result.ask.question")}
              htmlFor="ask-question"
              className="min-w-[240px] flex-1"
            >
              <input
                id="ask-question"
                className="input"
                value={ai.question}
                onChange={(event) => setAiDraft({ question: event.target.value })}
                placeholder={t("result.ask.questionPlaceholder")}
              />
            </Field>
            <button type="button" className="btn" onClick={() => void loadAiPlan(resultPath)}>
              {t("result.ask.review")}
            </button>
          </div>
          {plan && (
            <div className="flex flex-col gap-2">
              <p className="text-[length:var(--text-sm)]">
                {t("result.ask.plan", {
                  provider: plan.provider,
                  model: plan.model,
                  files: formatCount(plan.context_files, language),
                  size: plan.context_bytes_display,
                  tokens: formatCount(plan.estimated_tokens, language),
                })}
              </p>
              {plan.critical_findings === null ? (
                <Callout tone="warning">{t("result.ask.notVerified")}</Callout>
              ) : (
                plan.critical_findings > 0 && (
                  <Callout tone="danger">
                    {t("result.ask.critical", { count: plan.critical_findings })}
                  </Callout>
                )
              )}
              {plan.exceeds_context && <Callout tone="warning">{t("result.ask.tooLarge")}</Callout>}
              {plan.refusal && !plan.overridable ? (
                <Callout tone="danger">{plan.refusal}</Callout>
              ) : (
                <>
                  {plan.overridable && (
                    <label className="flex items-center gap-2 text-[length:var(--text-sm)]">
                      <input
                        type="checkbox"
                        checked={ai.override}
                        onChange={(event) => setAiDraft({ override: event.target.checked })}
                      />
                      {t("result.ask.override")}
                    </label>
                  )}
                  <button
                    type="button"
                    className="btn btn-primary w-fit"
                    disabled={ai.sending || (plan.overridable && !ai.override)}
                    onClick={() => void sendAiQuestion(resultPath)}
                  >
                    <Send className="size-3.5" aria-hidden />
                    {ai.sending ? t("result.ask.sending") : t("result.ask.send")}
                  </button>
                </>
              )}
              <p className="text-[length:var(--text-xs)] text-fg-3">{t("result.ask.leaves")}</p>
            </div>
          )}
          {ai.answer && (
            <div className="flex flex-col gap-2">
              {ai.answer.stopped_early && (
                <Callout tone="warning">
                  {t("result.ask.stoppedEarly", { reason: ai.answer.stopped_early })}
                </Callout>
              )}
              <pre className="selectable max-h-80 overflow-auto rounded-[var(--radius-sm)] border border-line bg-surface-2 p-3 text-[length:var(--text-sm)] whitespace-pre-wrap">
                {ai.answer.text}
              </pre>
              <div className="flex items-center gap-3">
                <button type="button" className="btn btn-sm" onClick={() => void copyAnswer()}>
                  <Copy className="size-3" aria-hidden />
                  {t("result.ask.copyAnswer")}
                </button>
                <span className="text-[length:var(--text-xs)] text-fg-3">
                  {t("result.ask.saved", { path: baseName(ai.answer.answer_file) })}
                </span>
              </div>
            </div>
          )}
        </>
      )}
    </Panel>
  );
}
