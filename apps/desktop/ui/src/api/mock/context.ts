import type { Config } from "../types";

export type Args = Record<string, unknown>;
export type MockHandler = (args: Args) => unknown;
export type MockHandlers = Record<string, MockHandler>;

export interface MockContext {
  emit(event: string, payload: unknown): void;
  /** Milliseconds between simulated progress events. */
  tickMs: number;
  settings: { current: Config };
  rarTool: string | null;
}

export function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}
