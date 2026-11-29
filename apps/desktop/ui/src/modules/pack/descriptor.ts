import {
  BarChart3,
  Eye,
  FileOutput,
  FolderOpen,
  History,
  Package,
  PackageCheck,
  Settings2,
  ShieldCheck,
  Sparkles,
} from "lucide-react";

import type { ModuleDescriptor } from "../types";
import { AnalyticsSlide } from "./AnalyticsSlide";
import { ExportSlide } from "./ExportSlide";
import { HistorySlide } from "./HistorySlide";
import { PreviewSlide } from "./PreviewSlide";
import { ProjectSlide } from "./ProjectSlide";
import { ResultSlide } from "./ResultSlide";
import { SecuritySlide } from "./SecuritySlide";
import { SettingsSlide } from "./SettingsSlide";
import { SterileSlide } from "./SterileSlide";

export const packModule: ModuleDescriptor = {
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
};
