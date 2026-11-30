import { Route, SquareTerminal, Variable, Wrench } from "lucide-react";

import { lazySlide } from "../lazySlide";
import type { ModuleDescriptor } from "../types";

const PathSlide = lazySlide(() => import("./PathSlide"), "PathSlide");
const ToolsSlide = lazySlide(() => import("./ToolsSlide"), "ToolsSlide");
const VariablesSlide = lazySlide(() => import("./VariablesSlide"), "VariablesSlide");

export const environmentModule: ModuleDescriptor = {
  id: "environment",
  titleKey: "module.environment",
  descriptionKey: "module.environment.description",
  icon: SquareTerminal,
  hue: 260,
  slides: [
    {
      id: "tools",
      titleKey: "env.slide.tools",
      icon: Wrench,
      Component: ToolsSlide,
    },
    {
      id: "variables",
      titleKey: "env.slide.variables",
      icon: Variable,
      Component: VariablesSlide,
    },
    {
      id: "path",
      titleKey: "env.slide.path",
      icon: Route,
      Component: PathSlide,
    },
  ],
};
