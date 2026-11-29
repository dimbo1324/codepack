import { describe, expect, it } from "vitest";

import { createRunChannel } from "./runChannel";

type Progress = { run_id: string; n: number };
type Final = { run_id: string; ok: boolean };

describe("run channel", () => {
  it("ignores everything while no run was requested", () => {
    const channel = createRunChannel<Progress, Final>();
    expect(channel.accept({ run_id: "a", n: 1 })).toEqual([]);
    expect(channel.acceptFinal({ run_id: "a", ok: true })).toBeNull();
    expect(channel.adopt("a")).toEqual({ progress: [], final: null });
  });

  it("buffers events that arrive before the id is known and replays them in order", () => {
    const channel = createRunChannel<Progress, Final>();
    channel.begin();
    channel.accept({ run_id: "a", n: 1 });
    channel.accept({ run_id: "old", n: 9 });
    channel.accept({ run_id: "a", n: 2 });
    expect(channel.adopt("a").progress.map((event) => event.n)).toEqual([1, 2]);
    expect(channel.runId).toBe("a");
  });

  it("delivers only the adopted run's events afterwards", () => {
    const channel = createRunChannel<Progress, Final>();
    channel.begin();
    channel.adopt("a");
    expect(channel.accept({ run_id: "b", n: 1 })).toEqual([]);
    expect(channel.accept({ run_id: "a", n: 2 })).toHaveLength(1);
    expect(channel.acceptFinal({ run_id: "b", ok: true })).toBeNull();
    expect(channel.acceptFinal({ run_id: "a", ok: true })).toEqual({ run_id: "a", ok: true });
    expect(channel.runId).toBeNull();
  });

  it("hands over a final event that beat the start call", () => {
    const channel = createRunChannel<Progress, Final>();
    channel.begin();
    expect(channel.acceptFinal({ run_id: "a", ok: false })).toBeNull();
    const adopted = channel.adopt("a");
    expect(adopted.final).toEqual({ run_id: "a", ok: false });
    expect(channel.runId).toBeNull();
  });

  it("forgets everything on reset", () => {
    const channel = createRunChannel<Progress, Final>();
    channel.begin();
    channel.accept({ run_id: "a", n: 1 });
    channel.reset();
    expect(channel.pending).toBe(false);
    expect(channel.adopt("a").progress).toEqual([]);
  });
});
