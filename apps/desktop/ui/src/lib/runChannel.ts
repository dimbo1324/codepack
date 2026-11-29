// Run-id bookkeeping for background jobs that report through events.
//
// A `start_*` command registers the run and starts it before returning, so its events —
// even its final one, for a very short run — can arrive while the `invoke()` promise is
// still in flight. Those are buffered by run id and replayed on adoption; events for any
// other run are ignored, so a previous, still-finishing run is never mistaken for this one.

export interface RunEvent {
  run_id: string;
}

const EARLY_EVENT_LIMIT = 512;

export interface Adopted<P, F> {
  progress: P[];
  final: F | null;
}

export interface RunChannel<P extends RunEvent, F extends RunEvent> {
  /** A start was requested; the id is not known yet. */
  begin(): void;
  /** The start call resolved: everything that arrived for this run so far, in order. */
  adopt(runId: string): Adopted<P, F>;
  /** The progress events to apply now: `[event]`, or `[]` when buffered or foreign. */
  accept(event: P): P[];
  /** The final event when it belongs to the current run, else `null`. */
  acceptFinal(event: F): F | null;
  reset(): void;
  readonly runId: string | null;
  readonly pending: boolean;
}

export function createRunChannel<P extends RunEvent, F extends RunEvent = RunEvent>(): RunChannel<
  P,
  F
> {
  let runId: string | null = null;
  let pending = false;
  let early: Record<string, P[]> = {};
  let earlyFinal: Record<string, F> = {};

  const clear = () => {
    early = {};
    earlyFinal = {};
  };

  return {
    begin() {
      runId = null;
      pending = true;
      clear();
    },
    adopt(id) {
      const adopted = { progress: early[id] ?? [], final: earlyFinal[id] ?? null };
      clear();
      pending = false;
      runId = adopted.final ? null : id;
      return adopted;
    },
    accept(event) {
      if (runId === null) {
        if (!pending) return [];
        const buffered = early[event.run_id] ?? [];
        if (buffered.length < EARLY_EVENT_LIMIT) buffered.push(event);
        early[event.run_id] = buffered;
        return [];
      }
      return event.run_id === runId ? [event] : [];
    },
    acceptFinal(event) {
      if (runId === null) {
        if (pending) earlyFinal[event.run_id] = event;
        return null;
      }
      if (event.run_id !== runId) return null;
      runId = null;
      return event;
    },
    reset() {
      runId = null;
      pending = false;
      clear();
    },
    get runId() {
      return runId;
    },
    get pending() {
      return pending;
    },
  };
}
