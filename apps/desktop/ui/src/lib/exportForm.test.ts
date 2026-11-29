import { describe, expect, it } from "vitest";

import {
  archiveFormatOptions,
  archiveFormIssues,
  asArchiveFormat,
  effectiveArchiveFormat,
  singleFileFormIssues,
  singleFileTarget,
  sterileDefaults,
  sterileFormIssues,
} from "./exportForm";

const DESKTOP = "C:\\Users\\me\\Desktop";

describe("archive formats", () => {
  it("lists RAR disabled, with the install hint, when no tool is found", () => {
    const rar = archiveFormatOptions(null).find((option) => option.value === "rar");
    expect(rar).toMatchObject({ disabled: true, hintKey: "archive.format.rar.unavailable" });
  });

  it("enables RAR when a tool is found", () => {
    const rar = archiveFormatOptions("C:\\Program Files\\WinRAR\\Rar.exe").find(
      (option) => option.value === "rar",
    );
    expect(rar).toMatchObject({ disabled: false, hintKey: "archive.format.hint.rar" });
  });

  it("normalises unknown and unavailable stored values to ZIP", () => {
    expect(asArchiveFormat("tar")).toBe("zip");
    expect(effectiveArchiveFormat("rar", null)).toBe("zip");
    expect(effectiveArchiveFormat("rar", "rar")).toBe("rar");
    expect(effectiveArchiveFormat("7z", null)).toBe("7z");
  });
});

describe("archive form", () => {
  const ok = {
    hasProject: true,
    outDir: DESKTOP,
    format: "zip" as const,
    rarTool: null,
    busy: false,
  };

  it("has no issues when everything is set", () => {
    expect(archiveFormIssues(ok)).toEqual([]);
  });

  it("names each missing prerequisite", () => {
    expect(archiveFormIssues({ ...ok, hasProject: false, outDir: "  " })).toEqual([
      "export.issue.project",
      "export.issue.destination",
    ]);
    expect(archiveFormIssues({ ...ok, format: "rar" })).toEqual(["export.issue.rar"]);
    expect(archiveFormIssues({ ...ok, busy: true })).toEqual(["export.issue.running"]);
  });
});

describe("single-file form", () => {
  it("requires a project and a destination", () => {
    expect(singleFileFormIssues({ hasProject: true, outputPath: "x.md", busy: false })).toEqual([]);
    expect(singleFileFormIssues({ hasProject: false, outputPath: null, busy: false })).toEqual([
      "export.issue.project",
      "export.issue.destination",
    ]);
  });

  it("defaults to the Desktop with the backend's suggested name", () => {
    expect(singleFileTarget(null, DESKTOP, "proj_source.md", "md")).toEqual({
      path: `${DESKTOP}\\proj_source.md`,
      custom: false,
    });
  });

  it("recomputes a default target but keeps a chosen one, swapping only the extension", () => {
    const fromDefault = singleFileTarget(
      { path: `${DESKTOP}\\proj_source.md`, custom: false },
      DESKTOP,
      "proj_source.txt",
      "txt",
    );
    expect(fromDefault.path).toBe(`${DESKTOP}\\proj_source.txt`);
    const chosen = singleFileTarget(
      { path: "D:\\dump\\all.md", custom: true },
      DESKTOP,
      "ignored.txt",
      "txt",
    );
    expect(chosen).toEqual({ path: "D:\\dump\\all.txt", custom: true });
  });
});

describe("sterile copy", () => {
  it("defaults to a new folder and archive on the Desktop named after the source", () => {
    expect(sterileDefaults(DESKTOP, "C:\\code\\shop", "zip")).toEqual({
      destination: `${DESKTOP}\\shop-sterile`,
      archive: `${DESKTOP}\\shop-sterile.zip`,
    });
    expect(sterileDefaults("/home/me/Desktop", null, "7z").destination).toBe(
      "/home/me/Desktop/sterile-copy-sterile",
    );
  });

  it("checks the archive only when one is requested", () => {
    const base = {
      source: "C:\\code\\shop",
      destination: `${DESKTOP}\\shop-sterile`,
      archiveEnabled: false,
      archivePath: null,
      format: "rar" as const,
      rarTool: null,
      busy: false,
    };
    expect(sterileFormIssues(base)).toEqual([]);
    expect(sterileFormIssues({ ...base, archiveEnabled: true })).toEqual([
      "export.issue.destination",
      "export.issue.rar",
    ]);
    expect(sterileFormIssues({ ...base, source: null })).toEqual(["sterile.source.missing"]);
  });
});
