// The AI API path on the Result slide — the only network use in the application. It takes
// deliberate steps: the integration on in settings, a key stored, the plan reviewed, and
// for critical findings a separate override. Kept in a store so an answer that arrives
// while the user is on another slide is not lost.
import { create } from "zustand";

import { aiApiAsk, aiApiPlan, aiApiStatus } from "@/api/client";
import type { AiAnswerResult, AiApiStatus, AiFinishedEvent, AiSendPlan } from "@/api/types";
import { createRunChannel, type RunEvent } from "@/lib/runChannel";
import { eventFailure } from "@/lib/commandErrors";
import { reportError } from "@/store/toasts";

export interface AiRunState {
  status: AiApiStatus | null;
  plan: AiSendPlan | null;
  question: string;
  model: string;
  override: boolean;
  sending: boolean;
  answer: AiAnswerResult | null;
}

const initial: AiRunState = {
  status: null,
  plan: null,
  question: "",
  model: "",
  override: false,
  sending: false,
  answer: null,
};

export const useAiRun = create<AiRunState>()(() => ({ ...initial }));

const channel = createRunChannel<RunEvent, AiFinishedEvent>();

export function resetAiRun(): void {
  channel.reset();
  useAiRun.setState({ ...initial });
}

export function setAiStatus(status: AiApiStatus | null): void {
  useAiRun.setState({ status });
}

/** A credential store that cannot be reached leaves the card out rather than raising a
 * toast over somebody reading their results. */
export async function refreshAiStatus(): Promise<void> {
  try {
    setAiStatus(await aiApiStatus());
  } catch {
    setAiStatus(null);
  }
}

export function setAiDraft(patch: Partial<Pick<AiRunState, "question" | "model" | "override">>) {
  useAiRun.setState(patch.model === undefined ? patch : { ...patch, plan: null, override: false });
}

export async function loadAiPlan(resultPath: string): Promise<void> {
  try {
    const plan = await aiApiPlan(resultPath, useAiRun.getState().model || null);
    useAiRun.setState({ plan, override: false });
  } catch (error) {
    reportError("result.ask.failed", error);
  }
}

function applyFinished(event: AiFinishedEvent): void {
  useAiRun.setState({ sending: false, answer: event.answer });
  const failure = eventFailure(event);
  if (!event.answer && failure) {
    reportError("result.ask.failed", failure);
  }
}

export function receiveAiFinished(event: AiFinishedEvent): void {
  const accepted = channel.acceptFinal(event);
  if (accepted) applyFinished(accepted);
}

export async function sendAiQuestion(resultPath: string): Promise<void> {
  const { question, model, override, sending } = useAiRun.getState();
  if (sending) return;
  channel.begin();
  useAiRun.setState({ sending: true, answer: null });
  try {
    const runId = await aiApiAsk(resultPath, question, model || null, override);
    const adopted = channel.adopt(runId);
    if (adopted.final) applyFinished(adopted.final);
  } catch (error) {
    channel.reset();
    useAiRun.setState({ sending: false });
    reportError("result.ask.failed", error);
  }
}
