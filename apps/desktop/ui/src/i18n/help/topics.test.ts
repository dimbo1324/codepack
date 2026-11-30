import { describe, expect, it } from "vitest";

import { GUIDE, GUIDE_SECTIONS } from "../guide";
import { MODULES } from "@/modules/registry";
import { translate } from "../translate";
import {
  HELP_ANCHORS,
  HELP_TOPIC_IDS,
  helpTopic,
  presetTopicId,
  profileTopicId,
  slideTopicId,
} from "./topics";

const LANGUAGES = ["en", "ru"] as const;
const anchors = GUIDE_SECTIONS.map((section) => section.anchor);

describe("help topics", () => {
  it("have a short and a full text in both languages for every id", () => {
    for (const language of LANGUAGES) {
      const t = (key: Parameters<typeof translate>[1]) => translate(language, key);
      for (const id of HELP_TOPIC_IDS) {
        const topic = helpTopic(t, id);
        expect({ id, language, short: topic.short.trim() === "" }).toEqual({
          id,
          language,
          short: false,
        });
        expect({ id, language, body: topic.body.trim() === "" }).toEqual({
          id,
          language,
          body: false,
        });
        expect(topic.body.length).toBeGreaterThan(topic.short.length);
      }
    }
  });

  it("point every topic at a Guide section that exists, in both languages", () => {
    for (const id of HELP_TOPIC_IDS) {
      expect(anchors).toContain(HELP_ANCHORS[id]);
      for (const language of LANGUAGES) {
        expect(GUIDE[language][HELP_ANCHORS[id]].body.trim()).not.toBe("");
      }
    }
  });

  it("give every Guide section a title and a body in both languages", () => {
    for (const language of LANGUAGES) {
      for (const anchor of anchors) {
        expect(GUIDE[language][anchor].title.trim()).not.toBe("");
        expect(GUIDE[language][anchor].body.trim()).not.toBe("");
      }
    }
    expect(new Set(anchors).size).toBe(anchors.length);
  });

  it("cover every screen of the built-in modules", () => {
    for (const module of MODULES) {
      if (module.id === "guide") continue;
      for (const slide of module.slides) {
        expect({
          module: module.id,
          slide: slide.id,
          topic: slideTopicId(module.id, slide.id),
        }).not.toEqual({
          module: module.id,
          slide: slide.id,
          topic: null,
        });
      }
    }
  });

  it("explain every screen of every module in both languages, in a full text longer than the hint", () => {
    for (const module of MODULES) {
      if (module.id === "guide") continue;
      for (const slide of module.slides) {
        const id = slideTopicId(module.id, slide.id);
        expect(id, `${module.id}/${slide.id} has a topic`).not.toBeNull();
        if (!id) continue;
        for (const language of LANGUAGES) {
          const t = (key: Parameters<typeof translate>[1]) => translate(language, key);
          const topic = helpTopic(t, id);
          expect(topic.short.trim(), `${id} ${language} short`).not.toBe("");
          expect(topic.body.length, `${id} ${language} body`).toBeGreaterThan(topic.short.length);
          expect(t(slide.titleKey).trim(), `${slide.id} ${language} title`).not.toBe("");
        }
      }
    }
  });

  it("find the topic of a profile and of a preset by what the backend sends", () => {
    expect(profileTopicId("ai_review")).toBe("profile.ai_review");
    expect(profileTopicId("unknown")).toBeNull();
    expect(presetTopicId("Онбординг")).toBe("preset.onboarding");
    expect(presetTopicId("nothing")).toBeNull();
  });
});
