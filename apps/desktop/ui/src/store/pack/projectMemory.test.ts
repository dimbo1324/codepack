import { beforeEach, describe, expect, it } from "vitest";

import {
  DEFAULT_PROJECT_SETTINGS,
  MAX_REMEMBERED_PROJECTS,
  rememberSettings,
  type RememberedProject,
  sanitizeProjects,
  settingsFor,
} from "@/lib/projectMemory";
import { CONTEXT_WINDOW_200K } from "@/lib/singleFile";
import { dirName } from "@/lib/paths";
import { installMock, resetStores } from "@/test/harness";

import { PREFERENCES_STORAGE_KEY, usePreferences } from "../preferences";
import { resetArchiveRun, setArchiveOutDir, useArchiveRun } from "./archiveRun";
import {
  chooseArchiveFormat,
  loadEnvironment,
  openProjectAt,
  resetSession,
  useSession,
} from "./session";
import {
  chooseSingleFileTarget,
  refreshSingleFileTarget,
  resetSingleFileTarget,
  setSingleFileFormat,
  setSingleFilePathStyle,
  setSingleFileSafety,
  setSingleFileScope,
  setSingleFileSplit,
  useSingleFile,
} from "./singleFileRun";

const SHOP = "C:\\code\\shop";
const BLOG = "C:\\code\\blog";

beforeEach(() => resetStores());

describe("remembered projects", () => {
  it("keeps a bounded list, the most recently changed first", () => {
    let list: RememberedProject[] = [];
    for (let index = 0; index <= MAX_REMEMBERED_PROJECTS; index += 1) {
      list = rememberSettings(list, `/p${index}`, { format: "txt" });
    }
    expect(list).toHaveLength(MAX_REMEMBERED_PROJECTS);
    expect(list[0]?.path).toBe(`/p${MAX_REMEMBERED_PROJECTS}`);
    expect(settingsFor(list, "/p0")).toEqual(DEFAULT_PROJECT_SETTINGS);

    list = rememberSettings(list, "/p1", { scope: "uncommitted" });
    expect(list[0]).toMatchObject({ path: "/p1", format: "txt", scope: "uncommitted" });
    expect(list).toHaveLength(MAX_REMEMBERED_PROJECTS);
  });

  it("accepts back only what the interface could have produced", () => {
    expect(sanitizeProjects("nonsense")).toEqual([]);
    const clean = sanitizeProjects([
      null,
      { path: "" },
      {
        path: "/p",
        format: "pdf",
        pathStyle: "absolute",
        safetyMode: 3,
        scope: "everything",
        splitMaxTokens: 12,
        singleFileDir: "",
        archiveDir: "/out",
        archiveFormat: "tar",
      },
      { path: "/p", format: "txt" },
    ]);
    expect(clean).toEqual([
      { ...DEFAULT_PROJECT_SETTINGS, path: "/p", pathStyle: "absolute", archiveDir: "/out" },
    ]);
    const many = Array.from({ length: 50 }, (_, index) => ({ path: `/p${index}` }));
    expect(sanitizeProjects(many)).toHaveLength(MAX_REMEMBERED_PROJECTS);
  });

  it("finds the folder of a chosen file on either platform", () => {
    expect(dirName("D:\\dump\\all.md")).toBe("D:\\dump");
    expect(dirName("D:\\all.md")).toBe("D:\\");
    expect(dirName("/home/me/all.md")).toBe("/home/me");
    expect(dirName("/all.md")).toBe("/");
    expect(dirName("all.md")).toBe("");
  });
});

describe("per-project restore", () => {
  async function setUp() {
    installMock({ pickSaveFile: () => "D:\\dumps\\shop.txt" });
    await loadEnvironment();
    await openProjectAt(SHOP);
  }

  it("gives each project its own choices back, and defaults to a new one", async () => {
    await setUp();
    await setSingleFileFormat("txt");
    setSingleFilePathStyle("absolute");
    setSingleFileSafety("safe");
    setSingleFileScope("last_export");
    setSingleFileSplit(CONTEXT_WINDOW_200K);
    chooseArchiveFormat("7z");
    setArchiveOutDir("D:\\archives");
    await chooseSingleFileTarget();

    await openProjectAt(BLOG);
    expect(useSingleFile.getState()).toMatchObject({
      format: "md",
      pathStyle: "relative",
      safetyMode: "balanced",
      scope: "all",
      splitMaxTokens: null,
      folder: null,
      target: null,
    });
    expect(useArchiveRun.getState().outDir).toBeNull();
    expect(useSession.getState().config?.archive_format).toBe("zip");

    await openProjectAt(SHOP);
    expect(useSingleFile.getState()).toMatchObject({
      format: "txt",
      pathStyle: "absolute",
      safetyMode: "safe",
      scope: "last_export",
      splitMaxTokens: CONTEXT_WINDOW_200K,
      folder: "D:\\dumps",
    });
    expect(useArchiveRun.getState().outDir).toBe("D:\\archives");
    expect(useSession.getState().config?.archive_format).toBe("7z");
    await refreshSingleFileTarget();
    expect(useSingleFile.getState().target).toEqual({
      path: "D:\\dumps\\shop_source.txt",
      custom: false,
    });
  });

  it("survives a restart through the persisted preferences", async () => {
    await setUp();
    setSingleFileScope("uncommitted");
    setArchiveOutDir("D:\\archives");
    const stored = localStorage.getItem(PREFERENCES_STORAGE_KEY) ?? "";

    resetSession();
    resetArchiveRun();
    usePreferences.setState({ projects: [] });
    localStorage.setItem(PREFERENCES_STORAGE_KEY, stored);
    await usePreferences.persist.rehydrate();

    await openProjectAt(SHOP);
    expect(useSingleFile.getState().scope).toBe("uncommitted");
    expect(useArchiveRun.getState().outDir).toBe("D:\\archives");
  });

  it("forgets a destination that is reset to the default", async () => {
    await setUp();
    await chooseSingleFileTarget();
    setArchiveOutDir("D:\\archives");
    await resetSingleFileTarget();
    setArchiveOutDir(null);
    await openProjectAt(BLOG);
    await openProjectAt(SHOP);
    expect(useSingleFile.getState().folder).toBeNull();
    expect(useArchiveRun.getState().outDir).toBeNull();
  });

  it("records nothing while no project is open", () => {
    setSingleFileScope("uncommitted");
    expect(usePreferences.getState().projects).toEqual([]);
  });
});
