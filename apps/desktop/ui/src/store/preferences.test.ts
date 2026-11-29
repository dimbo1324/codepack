import { beforeEach, describe, expect, it } from "vitest";

import { resetStores } from "@/test/harness";

import {
  DEFAULT_PREFERENCES,
  PREFERENCES_STORAGE_KEY,
  sanitizePreferences,
  usePreferences,
} from "./preferences";

function stored(): Record<string, unknown> {
  const raw = localStorage.getItem(PREFERENCES_STORAGE_KEY);
  return raw ? (JSON.parse(raw) as { state: Record<string, unknown> }).state : {};
}

describe("sanitizePreferences", () => {
  it("returns defaults for garbage", () => {
    expect(sanitizePreferences(null)).toEqual(DEFAULT_PREFERENCES);
    expect(sanitizePreferences("x")).toEqual(DEFAULT_PREFERENCES);
  });

  it("keeps valid values and drops invalid ones field by field", () => {
    const clean = sanitizePreferences({
      theme: "dark",
      language: "de",
      activeModule: "system",
      slideByModule: { pack: "export", system: 3, other: "" },
      consentVersion: -1,
      systemAutoRefresh: "yes",
      exportMode: "single",
    });
    expect(clean).toMatchObject({
      theme: "dark",
      language: "en",
      activeModule: "system",
      slideByModule: { pack: "export" },
      consentVersion: 0,
      systemAutoRefresh: false,
      exportMode: "single",
    });
  });
});

describe("preference store", () => {
  beforeEach(() => resetStores());

  it("persists choices to local storage", () => {
    const store = usePreferences.getState();
    store.setTheme("light");
    store.setLanguage("ru");
    store.navigate("system", "ports");
    store.acceptConsent(3);
    expect(stored()).toMatchObject({
      theme: "light",
      language: "ru",
      activeModule: "system",
      slideByModule: { system: "ports" },
      consentVersion: 3,
    });
  });

  it("remembers the last slide per module independently", () => {
    const store = usePreferences.getState();
    store.setSlide("pack", "export");
    store.setSlide("system", "ports");
    store.setActiveModule("pack");
    expect(usePreferences.getState().slideByModule).toEqual({ pack: "export", system: "ports" });
  });

  it("seeds theme and language from the settings file only once", () => {
    const store = usePreferences.getState();
    store.seedFromSettings("dark", "ru");
    store.setTheme("light");
    usePreferences.getState().seedFromSettings("dark", "en");
    expect(usePreferences.getState()).toMatchObject({
      theme: "light",
      language: "ru",
      seededFromSettings: true,
    });
  });

  it("rehydrates through the sanitiser", async () => {
    localStorage.setItem(
      PREFERENCES_STORAGE_KEY,
      JSON.stringify({ state: { theme: "purple", language: "ru", consentVersion: 1 }, version: 0 }),
    );
    await usePreferences.persist.rehydrate();
    expect(usePreferences.getState()).toMatchObject({
      theme: "system",
      language: "ru",
      consentVersion: 1,
    });
  });
});
