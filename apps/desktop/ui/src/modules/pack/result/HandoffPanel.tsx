import { Copy, Package } from "lucide-react";
import { useEffect, useState } from "react";

import { listLocalAgents, prepareHandoff } from "@/api/client";
import type { HandoffResult, LocalAgentInfo } from "@/api/types";
import { useT } from "@/i18n/useT";
import { copyText } from "@/lib/clipboard";
import { pushToast, reportError } from "@/store/toasts";
import { Field, Panel } from "@/ui/layout";

/** Nothing is sent and nothing is launched: the agent already runs on this machine and
 * reads the folder itself. This writes the briefing file and shows the command. */
export function HandoffPanel({ resultPath }: { resultPath: string }) {
  const t = useT();
  const [agents, setAgents] = useState<LocalAgentInfo[]>([]);
  const [agent, setAgent] = useState("");
  const [question, setQuestion] = useState("");
  const [handoff, setHandoff] = useState<HandoffResult | null>(null);
  const [preparing, setPreparing] = useState(false);

  useEffect(() => {
    let live = true;
    listLocalAgents()
      .then((loaded) => {
        if (!live) return;
        setAgents(loaded);
        setAgent((current) => current || loaded[0]?.id || "");
      })
      .catch((error: unknown) => reportError("result.handoff.failed", error));
    return () => {
      live = false;
    };
  }, []);

  const prepare = async () => {
    setPreparing(true);
    try {
      setHandoff(await prepareHandoff(resultPath, agent, question));
    } catch (error) {
      reportError("result.handoff.failed", error);
    } finally {
      setPreparing(false);
    }
  };

  // Both lines: the command only works from inside the bundle.
  const command = handoff ? `cd "${handoff.working_dir}"\n${handoff.command}` : "";

  const copy = async () => {
    const copied = await copyText(command);
    pushToast(copied ? "success" : "danger", copied ? "common.copied" : "common.copyFailed");
  };

  return (
    <Panel title={t("result.handoff")} subtitle={t("result.handoff.lede")}>
      <div className="flex flex-wrap items-end gap-3">
        <Field label={t("result.handoff.agent")} htmlFor="handoff-agent" className="w-48">
          <select
            id="handoff-agent"
            className="select"
            value={agent}
            onChange={(event) => setAgent(event.target.value)}
          >
            {agents.map((entry) => (
              <option key={entry.id} value={entry.id}>
                {entry.display_name}
              </option>
            ))}
          </select>
        </Field>
        <Field
          label={t("result.handoff.question")}
          htmlFor="handoff-question"
          className="min-w-[240px] flex-1"
        >
          <input
            id="handoff-question"
            className="input"
            value={question}
            onChange={(event) => setQuestion(event.target.value)}
            placeholder={t("result.handoff.questionPlaceholder")}
          />
        </Field>
        <button
          type="button"
          className="btn btn-primary"
          disabled={preparing || agents.length === 0}
          onClick={() => void prepare()}
        >
          <Package className="size-3.5" aria-hidden />
          {t("result.handoff.prepare")}
        </button>
      </div>
      {handoff && (
        <div className="flex flex-col gap-2">
          <p className="text-[length:var(--text-sm)]">{t("result.handoff.ready")}</p>
          <pre className="num selectable overflow-auto rounded-[var(--radius-sm)] border border-line bg-surface-2 p-2 text-[length:var(--text-xs)]">
            {command}
          </pre>
          <div className="flex items-center gap-3">
            <button type="button" className="btn btn-sm" onClick={() => void copy()}>
              <Copy className="size-3" aria-hidden />
              {t("result.handoff.copyCommand")}
            </button>
            <span className="text-[length:var(--text-xs)] text-fg-3">
              {t("result.handoff.local")}
            </span>
          </div>
        </div>
      )}
    </Panel>
  );
}
