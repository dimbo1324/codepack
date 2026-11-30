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
      icon: FolderOpen,
      Component: ProjectSlide,
    },
    {
      id: "settings",
      titleKey: "pack.settings",
      icon: Settings2,
      Component: SettingsSlide,
    },
    {
      id: "security",
      titleKey: "pack.security",
      icon: ShieldCheck,
      Component: SecuritySlide,
    },
    {
      id: "preview",
      titleKey: "pack.preview",
      icon: Eye,
      Component: PreviewSlide,
    },
    {
      id: "export",
      titleKey: "pack.export",
      icon: FileOutput,
      Component: ExportSlide,
    },
    {
      id: "result",
      titleKey: "pack.result",
      icon: PackageCheck,
      Component: ResultSlide,
    },
    {
      id: "analytics",
      titleKey: "pack.analytics",
      icon: BarChart3,
      Component: AnalyticsSlide,
    },
    {
      id: "history",
      titleKey: "pack.history",
      icon: History,
      Component: HistorySlide,
    },
    {
      id: "sterile",
      titleKey: "pack.sterile",
      icon: Sparkles,
      Component: SterileSlide,
    },
  ],
};
