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
      subtitleKey: "system.overview.subtitle",
      descriptionKey: "system.overview.description",
      icon: Gauge,
      Component: OverviewSlide,
    },
    {
      id: "processes",
      titleKey: "system.processes",
      subtitleKey: "system.processes.subtitle",
      descriptionKey: "system.processes.description",
      icon: ListTree,
      Component: ProcessesSlide,
    },
    {
      id: "ports",
      titleKey: "system.ports",
      subtitleKey: "system.ports.subtitle",
      descriptionKey: "system.ports.description",
      icon: Cable,
      Component: PortsSlide,
    },
  ],
};
