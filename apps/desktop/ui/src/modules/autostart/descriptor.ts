import { List, Power } from "lucide-react";

import { lazySlide } from "../lazySlide";
import type { ModuleDescriptor } from "../types";

const AutostartSlide = lazySlide(() => import("./AutostartSlide"), "AutostartSlide");

export const autostartModule: ModuleDescriptor = {
  id: "autostart",
  titleKey: "module.autostart",
  icon: Power,
  hue: 266,
  slides: [
    {
      id: "entries",
      titleKey: "autostart.slide.entries",
      icon: List,
      Component: AutostartSlide,
    },
  ],
};
