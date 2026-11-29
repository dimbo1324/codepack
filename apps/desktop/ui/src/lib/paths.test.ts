import { describe, expect, it } from "vitest";

import { baseName, joinPath, replaceExtension } from "./paths";

describe("paths", () => {
  it("takes the last segment with either separator and trailing slashes", () => {
    expect(baseName("C:\\Users\\me\\proj\\")).toBe("proj");
    expect(baseName("/home/me/proj")).toBe("proj");
    expect(baseName("plain")).toBe("plain");
  });

  it("joins with the separator the directory already uses", () => {
    expect(joinPath("C:\\Users\\me\\Desktop", "a.md")).toBe("C:\\Users\\me\\Desktop\\a.md");
    expect(joinPath("C:\\Users\\me\\Desktop\\", "a.md")).toBe("C:\\Users\\me\\Desktop\\a.md");
    expect(joinPath("/home/me/Desktop/", "a.md")).toBe("/home/me/Desktop/a.md");
    expect(joinPath("/", "a.md")).toBe("/a.md");
  });

  it("swaps or appends an extension on the file name only", () => {
    expect(replaceExtension("C:\\out\\proj.md", "txt")).toBe("C:\\out\\proj.txt");
    expect(replaceExtension("/a.b/proj", "zip")).toBe("/a.b/proj.zip");
    expect(replaceExtension("/x/.hidden", "7z")).toBe("/x/.hidden.7z");
  });
});
