import { BookOpen } from "lucide-react";

import type { ModuleDescriptor } from "../types";
import { GuideSlide } from "./GuideSlide";

export const guideModule: ModuleDescriptor = {
  id: "guide",
  titleKey: "module.guide",
  icon: BookOpen,
  hue: 256,
  slides: [
    {
      id: "guide",
      titleKey: "guide.slide",
      icon: BookOpen,
      Component: GuideSlide,
    },
  ],
};
