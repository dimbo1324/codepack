import { Activity, Cable, Gauge, ListTree } from "lucide-react";

import { lazySlide } from "../lazySlide";
import type { ModuleDescriptor } from "../types";

const OverviewSlide = lazySlide(() => import("./OverviewSlide"), "OverviewSlide");
const PortsSlide = lazySlide(() => import("./PortsSlide"), "PortsSlide");
const ProcessesSlide = lazySlide(() => import("./ProcessesSlide"), "ProcessesSlide");

export const systemModule: ModuleDescriptor = {
  id: "system",
  titleKey: "module.system",
  descriptionKey: "module.system.description",
  icon: Activity,
  hue: 236,
  slides: [
    {
      id: "overview",
      titleKey: "system.overview",
      icon: Gauge,
      Component: OverviewSlide,
    },
    {
      id: "processes",
      titleKey: "system.processes",
      icon: ListTree,
      Component: ProcessesSlide,
    },
    {
      id: "ports",
      titleKey: "system.ports",
      icon: Cable,
      Component: PortsSlide,
    },
  ],
};
