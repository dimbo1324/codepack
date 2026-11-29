import { waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { defaultConfig } from "@/api/mock/fixtures";
import { subscribeBackendEvents } from "@/app/useBackendEvents";
import { installMock, resetStores } from "@/test/harness";

import { usePreferences } from "../preferences";
import { useSystem, refreshSystem } from "../system";
import { useToasts } from "../toasts";
import {
  cancelArchiveExport,
  receiveArchiveProgress,
  startArchiveExport,
  useArchiveRun,
} from "./archiveRun";
import {
  isPreviewStale,
  loadEnvironment,
  openProjectAt,
  previewStamp,
  runPreview,
  setOverride,
  updateConfig,
  useSession,
} from "./session";
import { refreshSingleFileTarget, setSingleFileFormat, useSingleFile } from "./singleFileRun";

let unsubscribe: (() => void) | null = null;

beforeEach(() => resetStores());
afterEach(() => {
  unsubscribe?.();
  unsubscribe = null;
});

function installWithEvents(options: Parameters<typeof installMock>[0] = {}) {
  const mock = installMock(options);
  unsubscribe = subscribeBackendEvents();
  return mock;
}

describe("session", () => {
  it("opens a project, resets the session and moves to Settings", async () => {
    installMock();
    usePreferences.getState().navigate("pack", "project");
    expect(await openProjectAt("C:\\code\\shop")).toBe(true);
    expect(useSession.getState().project?.root).toBe("C:\\code\\shop");
    expect(usePreferences.getState().slideByModule.pack).toBe("settings");
  });

  it("reports a failed open as a danger toast and stays put", async () => {
    installMock({
      overrides: { open_project: () => Promise.reject({ message: "no such folder" }) },
    });
    expect(await openProjectAt("X:\\missing")).toBe(false);
    expect(useToasts.getState().items[0]).toMatchObject({
      tone: "danger",
      detail: "no such folder",
    });
    expect(useSession.getState().project).toBeNull();
  });

  it("marks a preview stale once a plan-shaping setting or override changes", async () => {
    installMock();
    await openProjectAt("C:\\code\\shop");
    await runPreview();
    expect(isPreviewStale(useSession.getState())).toBe(false);
    updateConfig({ developer_context: "irrelevant to the plan" });
    expect(isPreviewStale(useSession.getState())).toBe(false);
    setOverride(".env", true);
    expect(isPreviewStale(useSession.getState())).toBe(true);
  });

  it("fingerprints overrides independent of insertion order", () => {
    const config = defaultConfig();
    expect(previewStamp(config, { a: true, b: false })).toBe(
      previewStamp(config, { b: false, a: true }),
    );
    expect(previewStamp(config, {})).not.toBe(previewStamp({ ...config, token_budget: 5 }, {}));
  });
});

describe("archive export", () => {
  it("runs to completion against the default Desktop folder and lands on Result", async () => {
    const mock = installWithEvents();
    await loadEnvironment();
    await openProjectAt("C:\\code\\shop");
    await startArchiveExport();
    expect(mock.calls.find((call) => call.command === "start_export")?.args.outDir).toBe(
      "C:\\Users\\demo\\Desktop",
    );
    await waitFor(() => expect(useArchiveRun.getState().result?.successful).toBe(true));
    expect(useArchiveRun.getState().stepsDone).toBe(8);
    expect(useArchiveRun.getState().log.length).toBeGreaterThan(0);
    expect(usePreferences.getState().slideByModule.pack).toBe("result");
  });

  it("can be cancelled while running", async () => {
    installWithEvents({ tickMs: 20 });
    await loadEnvironment();
    await openProjectAt("C:\\code\\shop");
    await startArchiveExport();
    await cancelArchiveExport();
    expect(useArchiveRun.getState().cancelling).toBe(true);
    await waitFor(() => expect(useArchiveRun.getState().result?.cancelled).toBe(true));
    expect(useArchiveRun.getState().running).toBe(false);
  });

  it("ignores progress from a run it did not start", () => {
    receiveArchiveProgress({
      run_id: "stranger",
      message: "x",
      step: "1/8: plan",
      step_finished: true,
    });
    expect(useArchiveRun.getState().log).toEqual([]);
  });
});

describe("single file", () => {
  it("defaults to the Desktop and follows the format until the user picks a path", async () => {
    installMock();
    await loadEnvironment();
    await openProjectAt("C:\\code\\shop");
    await refreshSingleFileTarget();
    expect(useSingleFile.getState().target).toEqual({
      path: "C:\\Users\\demo\\Desktop\\shop_source.md",
      custom: false,
    });
    await setSingleFileFormat("txt");
    expect(useSingleFile.getState().target?.path).toBe("C:\\Users\\demo\\Desktop\\shop_source.txt");
  });
});

describe("system", () => {
  it("runs one refresh at a time", async () => {
    const mock = installMock();
    await Promise.all([refreshSystem(), refreshSystem(), refreshSystem()]);
    expect(mock.calls.filter((call) => call.command === "system_snapshot")).toHaveLength(1);
    expect(useSystem.getState().loaded).toBe(true);
    expect(useSystem.getState().processes.length).toBeGreaterThan(1000);
  });

  it("refreshes only the requested part", async () => {
    const mock = installMock();
    await refreshSystem("ports");
    expect(mock.calls.map((call) => call.command)).toEqual(["list_ports"]);
    expect(useSystem.getState().ports.length).toBeGreaterThan(0);
    expect(useSystem.getState().processes).toEqual([]);
  });
});
