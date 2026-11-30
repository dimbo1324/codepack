export interface LocalAgentInfo {
  id: string;
  display_name: string;
  command: string;
}

/** Never carries the key: `key_stored` is answered without reading the secret. */
export interface AiApiStatus {
  provider: string;
  provider_display_name: string;
  enabled: boolean;
  key_stored: boolean;
  known_models: AiModelInfo[];
}

export interface AiModelInfo {
  id: string;
  display_name: string;
  context_tokens: number;
}

export interface AiSendPlan {
  provider: string;
  model: string;
  context_files: number;
  context_bytes: number;
  context_bytes_display: string;
  estimated_tokens: number;
  /** `null` means the bundle carries no scan — not that it is clean. */
  critical_findings: number | null;
  exceeds_context: boolean;
  refusal: string | null;
  overridable: boolean;
}

export interface AiAnswerResult {
  text: string;
  model: string;
  input_tokens: number | null;
  output_tokens: number | null;
  stopped_early: string | null;
  answer_file: string;
}

export interface AiFinishedEvent {
  run_id: string;
  answer: AiAnswerResult | null;
  error: string | null;
  error_code?: string | null;
}

export interface HandoffResult {
  path: string;
  working_dir: string;
  command: string;
  agent_name: string;
}
