import { describe, expect, it } from "vitest";

import { DICTIONARIES, type Translate, translate } from "@/i18n/translate";

import { commandErrorMessage, describeCommandError } from "./commandErrors";
import errorRs from "../../../src-tauri/src/error.rs?raw";

const en: Translate = (key, params) => translate("en", key, params);
const ru: Translate = (key, params) => translate("ru", key, params);

function backendCodes(): string[] {
  const source = errorRs.split(String.fromCharCode(13)).join("");
  const block = source.slice(source.indexOf("pub mod code {"), source.indexOf("pub const ALL"));
  return [...block.matchAll(/pub const [A-Z_]+: &str = "([a-z_]+)";/g)].map((match) => match[1]!);
}

describe("command error sentences", () => {
  it("covers every code the backend defines, in both languages", () => {
    const codes = backendCodes();
    expect(codes.length).toBeGreaterThan(20);
    for (const code of codes) {
      const key = `error.${code}` as keyof typeof DICTIONARIES.en;
      expect(DICTIONARIES.en[key], `en ${code}`).toBeTruthy();
      expect(DICTIONARIES.ru[key], `ru ${code}`).toBeTruthy();
    }
  });

  it("has no sentence for a code the backend does not define", () => {
    const codes = new Set(backendCodes());
    const keys = Object.keys(DICTIONARIES.en).filter((key) => key.startsWith("error."));
    for (const key of keys) expect(codes.has(key.slice("error.".length)), key).toBe(true);
  });

  it("renders a coded error in Russian with no Latin words", () => {
    for (const code of backendCodes()) {
      const text = describeCommandError(ru, { code, message: "English fallback" });
      expect(text, code).not.toContain("English fallback");
      expect(text.replace(/homedeck|JSON/g, ""), code).not.toMatch(/[A-Za-z]/);
    }
  });

  it("shows the localized sentence, not the backend text, for a known code", () => {
    const error = { code: "no_project", message: "no project directory was given" };
    expect(describeCommandError(en, error)).toBe("Choose a project folder first.");
    expect(describeCommandError(ru, error)).toBe("Сначала выберите папку проекта.");
  });

  it("falls back to the backend message for no code or an unknown one", () => {
    expect(describeCommandError(ru, { message: "disk on fire" })).toBe("disk on fire");
    expect(describeCommandError(ru, { code: "from_the_future", message: "boom" })).toBe("boom");
    expect(commandErrorMessage("plain")).toBe("plain");
  });
});
