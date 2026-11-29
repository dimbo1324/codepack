import { transport, type Unlisten } from "../transport";

export type { Unlisten } from "../transport";

export const call = <T>(command: string, args?: Record<string, unknown>): Promise<T> =>
  transport().invoke<T>(command, args);

export const on = <T>(event: string, handler: (payload: T) => void): Promise<Unlisten> =>
  transport().listen<T>(event, handler);
