import { ClipboardCheck, ClipboardList, HelpCircle, Hourglass, Play } from "lucide-react";

import { lazySlide } from "../lazySlide";
import type { ModuleDescriptor } from "../types";

const StartSlide = lazySlide(() => import("./StartSlide"), "StartSlide");
const QuestionsSlide = lazySlide(() => import("./QuestionsSlide"), "QuestionsSlide");
const ProgressSlide = lazySlide(() => import("./ProgressSlide"), "ProgressSlide");
const ResultSlide = lazySlide(() => import("./ResultSlide"), "ResultSlide");

export const inventoryModule: ModuleDescriptor = {
  id: "inventory",
  titleKey: "module.inventory",
  descriptionKey: "module.inventory.description",
  icon: ClipboardList,
  hue: 248,
  slides: [
    {
      id: "start",
      titleKey: "inventory.slide.start",
      icon: Play,
      Component: StartSlide,
    },
    {
      id: "questions",
      titleKey: "inventory.slide.questions",
      icon: HelpCircle,
      Component: QuestionsSlide,
    },
    {
      id: "progress",
      titleKey: "inventory.slide.progress",
      icon: Hourglass,
      Component: ProgressSlide,
    },
    {
      id: "result",
      titleKey: "inventory.slide.result",
      icon: ClipboardCheck,
      Component: ResultSlide,
    },
  ],
};
