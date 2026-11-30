import type { Language } from "@/api/types";

import type { GuideContent } from "./anchors";
import { guideEn } from "./en";
import { guideRu } from "./ru";

export { GUIDE_SECTIONS, type GuideAnchor, type GuideContent, type GuideEntry } from "./anchors";

export const GUIDE: Record<Language, GuideContent> = { en: guideEn, ru: guideRu };
