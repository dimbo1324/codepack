import { describe, expect, it } from "vitest";

import { type Translate, translate } from "@/i18n/translate";

import { reasonLabel } from "./reasons";

const en: Translate = (key, params) => translate("en", key, params);
const ru: Translate = (key, params) => translate("ru", key, params);

describe("reasonLabel", () => {
  it("translates the engine's fixed sentences, keeping what they name", () => {
    expect(reasonLabel(ru, "sensitive/binary suffix .pem")).toBe(
      "Чувствительный или двоичный тип файла (.pem)",
    );
    expect(reasonLabel(en, "not visited: the directory node_modules was skipped")).toBe(
      "Not visited: the folder node_modules was skipped",
    );
    expect(reasonLabel(ru, "excluded by the current profile and safe mode")).toMatch(/Исключён/);
  });

  it("leaves a sentence it does not know exactly as the engine wrote it", () => {
    expect(reasonLabel(ru, "something the engine invented")).toBe("something the engine invented");
  });
});
