import { describe, expect, it } from "vitest";

import { en, EN_PARTS } from "./en";
import { ru, RU_PARTS } from "./ru";
import { isTranslationKey, translate } from "./translate";

const placeholders = (text: string) =>
  [...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]).sort();

describe("dictionaries", () => {
  it("carry exactly the same keys", () => {
    expect(Object.keys(ru).sort()).toEqual(Object.keys(en).sort());
  });

  it("define every key in exactly one file", () => {
    for (const [parts, merged] of [
      [EN_PARTS, en],
      [RU_PARTS, ru],
    ] as const) {
      const declared = parts.reduce((total, part) => total + Object.keys(part).length, 0);
      expect(declared).toBe(Object.keys(merged).length);
    }
  });

  it("use the same placeholders in both languages", () => {
    for (const key of Object.keys(en) as (keyof typeof en)[]) {
      expect({ key, names: placeholders(ru[key]) }).toEqual({ key, names: placeholders(en[key]) });
    }
  });

  it("have no empty strings", () => {
    for (const value of [...Object.values(en), ...Object.values(ru)])
      expect(value.trim()).not.toBe("");
  });
});

describe("translate", () => {
  it("substitutes parameters and leaves unknown placeholders visible", () => {
    expect(translate("en", "export.progress", { current: 2, total: 8 })).toBe("Step 2 of 8");
    expect(translate("ru", "export.progress", { current: 2, total: 8 })).toBe("Шаг 2 из 8");
    expect(translate("en", "export.progress", { current: 2 })).toBe("Step 2 of {total}");
  });

  it("recognises keys", () => {
    expect(isTranslationKey("module.pack")).toBe(true);
    expect(isTranslationKey("nope.nope")).toBe(false);
  });
});
