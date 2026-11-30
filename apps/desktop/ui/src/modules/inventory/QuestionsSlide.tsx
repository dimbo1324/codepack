import { MessageCircleQuestion } from "lucide-react";

import { useT } from "@/i18n/useT";
import { questionText } from "@/lib/inventory";
import {
  answerQuestion,
  currentQuestion,
  pendingQuestions,
  skippedSections,
  useInventory,
} from "@/store/inventory";
import { EmptyState, Panel, ProgressBar } from "@/ui/layout";
import { HelpHint } from "@/ui/HelpHint";

import { useNow } from "./useNow";

export function QuestionsSlide() {
  const t = useT();
  const question = useInventory(currentQuestion);
  const index = useInventory((state) => state.questionIndex);
  const total = useInventory((state) => pendingQuestions(state).length);
  const deadline = useInventory((state) => state.deadline);
  const skipped = useInventory(skippedSections);
  const now = useNow(question !== null);

  if (!question || deadline === null) {
    return (
      <Panel>
        <EmptyState icon={MessageCircleQuestion} title={t("inventory.questions.none")} />
      </Panel>
    );
  }

  const totalMs = question.timeout_secs * 1000;
  const remainingMs = Math.max(0, deadline - now);
  const seconds = Math.min(question.timeout_secs, Math.ceil(remainingMs / 1000));
  const defaultAnswer = t(question.default_answer ? "inventory.yes" : "inventory.no");

  return (
    <Panel
      title={t("inventory.question.of", { current: index + 1, total })}
      className="max-w-[40rem]"
    >
      <div className="flex flex-col gap-4" data-testid="inventory-question">
        <p className="text-[length:var(--text-md)] font-medium">
          {questionText(t, question, skipped)}
        </p>
        <div className="flex items-center gap-2">
          <button type="button" className="btn btn-primary" onClick={() => answerQuestion(true)}>
            {t("inventory.yes")}
          </button>
          <button type="button" className="btn" onClick={() => answerQuestion(false)}>
            {t("inventory.no")}
          </button>
        </div>
        <div className="flex flex-col gap-1.5">
          <span className="flex items-center gap-1.5 text-[length:var(--text-xs)] text-fg-3">
            <span className="num" data-testid="inventory-countdown">
              {t("inventory.countdown", { answer: defaultAnswer, seconds })}
            </span>
            <HelpHint topic="inventory.countdown" about={t("inventory.countdown.label")} />
          </span>
          <ProgressBar
            value={totalMs > 0 ? (remainingMs / totalMs) * 100 : 0}
            label={t("inventory.countdown.label")}
          />
        </div>
      </div>
    </Panel>
  );
}
