import {
  Activity,
  BarChart3,
  Cable,
  Eye,
  FileOutput,
  FolderOpen,
  Gauge,
  History,
  ListTree,
  Package,
  PackageCheck,
  Settings2,
  ShieldCheck,
  Sparkles,
} from "lucide-react";

import { AnalyticsSlide } from "./pack/AnalyticsSlide";
import { ExportSlide } from "./pack/ExportSlide";
import { HistorySlide } from "./pack/HistorySlide";
import { PreviewSlide } from "./pack/PreviewSlide";
import { ProjectSlide } from "./pack/ProjectSlide";
import { ResultSlide } from "./pack/ResultSlide";
import { SecuritySlide } from "./pack/SecuritySlide";
import { SettingsSlide } from "./pack/SettingsSlide";
import { SterileSlide } from "./pack/SterileSlide";
import { assertUniqueIds } from "./resolve";
import { OverviewSlide } from "./system/OverviewSlide";
import { PortsSlide } from "./system/PortsSlide";
import { ProcessesSlide } from "./system/ProcessesSlide";
import type { ModuleDescriptor } from "./types";

/** Every module the application has, in switcher order (Alt+1, Alt+2, …). */
export const MODULES: ReadonlyArray<ModuleDescriptor> = [
  {
    id: "pack",
    titleKey: "module.pack",
    descriptionKey: "module.pack.description",
    icon: Package,
    hue: 252,
    slides: [
      {
        id: "project",
        titleKey: "pack.project",
        subtitleKey: "pack.project.subtitle",
        descriptionKey: "pack.project.description",
        icon: FolderOpen,
        Component: ProjectSlide,
      },
      {
        id: "settings",
        titleKey: "pack.settings",
        subtitleKey: "pack.settings.subtitle",
        descriptionKey: "pack.settings.description",
        icon: Settings2,
        Component: SettingsSlide,
      },
      {
        id: "security",
        titleKey: "pack.security",
        subtitleKey: "pack.security.subtitle",
        descriptionKey: "pack.security.description",
        icon: ShieldCheck,
        Component: SecuritySlide,
      },
      {
        id: "preview",
        titleKey: "pack.preview",
        subtitleKey: "pack.preview.subtitle",
        descriptionKey: "pack.preview.description",
        icon: Eye,
        Component: PreviewSlide,
      },
      {
        id: "export",
        titleKey: "pack.export",
        subtitleKey: "pack.export.subtitle",
        descriptionKey: "pack.export.description",
        icon: FileOutput,
        Component: ExportSlide,
      },
      {
        id: "result",
        titleKey: "pack.result",
        subtitleKey: "pack.result.subtitle",
        descriptionKey: "pack.result.description",
        icon: PackageCheck,
        Component: ResultSlide,
      },
      {
        id: "analytics",
        titleKey: "pack.analytics",
        subtitleKey: "pack.analytics.subtitle",
        descriptionKey: "pack.analytics.description",
        icon: BarChart3,
        Component: AnalyticsSlide,
      },
      {
        id: "history",
        titleKey: "pack.history",
        subtitleKey: "pack.history.subtitle",
        descriptionKey: "pack.history.description",
        icon: History,
        Component: HistorySlide,
      },
      {
        id: "sterile",
        titleKey: "pack.sterile",
        subtitleKey: "pack.sterile.subtitle",
        descriptionKey: "pack.sterile.description",
        icon: Sparkles,
        Component: SterileSlide,
      },
    ],
  },
  {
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
  },
];

assertUniqueIds(MODULES);
