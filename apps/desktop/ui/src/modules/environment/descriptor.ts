import { Route, SquareTerminal, Variable, Wrench } from "lucide-react";

import type { ModuleDescriptor } from "../types";
import { PathSlide } from "./PathSlide";
import { ToolsSlide } from "./ToolsSlide";
import { VariablesSlide } from "./VariablesSlide";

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
      subtitleKey: "env.slide.tools.subtitle",
      descriptionKey: "env.slide.tools.description",
      icon: Wrench,
      Component: ToolsSlide,
    },
    {
      id: "variables",
      titleKey: "env.slide.variables",
      subtitleKey: "env.slide.variables.subtitle",
      descriptionKey: "env.slide.variables.description",
      icon: Variable,
      Component: VariablesSlide,
    },
    {
      id: "path",
      titleKey: "env.slide.path",
      subtitleKey: "env.slide.path.subtitle",
      descriptionKey: "env.slide.path.description",
      icon: Route,
      Component: PathSlide,
    },
  ],
};
