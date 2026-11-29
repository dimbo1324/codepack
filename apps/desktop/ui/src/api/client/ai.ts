import type {
  AiApiStatus,
  AiFinishedEvent,
  AiSendPlan,
  HandoffResult,
  LocalAgentInfo,
} from "../types";
import { call, on } from "./core";

export const listLocalAgents = (): Promise<LocalAgentInfo[]> => call("list_local_agents");

/** Writes `AI_HANDOFF.md` into the bundle; nothing is sent and nothing is launched. */
export const prepareHandoff = (
  resultPath: string,
  agentId: string,
  question: string,
): Promise<HandoffResult> => call("prepare_handoff", { resultPath, agentId, question });

export const aiApiStatus = (): Promise<AiApiStatus> => call("ai_api_status");
export const aiApiPlan = (resultPath: string, model: string | null): Promise<AiSendPlan> =>
  call("ai_api_plan", { resultPath, model });

/** `overrideCritical` must come from a separate, deliberate action of the user. */
export const aiApiAsk = (
  resultPath: string,
  question: string,
  model: string | null,
  overrideCritical: boolean,
): Promise<string> => call("ai_api_ask", { resultPath, question, model, overrideCritical });
export const aiApiStoreKey = (key: string): Promise<AiApiStatus> =>
  call("ai_api_store_key", { key });
export const aiApiClearKey = (): Promise<AiApiStatus> => call("ai_api_clear_key");
export const onAiFinished = (handler: (event: AiFinishedEvent) => void) =>
  on("ai:finished", handler);
