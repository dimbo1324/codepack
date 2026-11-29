import { FileSearch, FolderTree, HardDrive, Recycle } from "lucide-react";

import { lazySlide } from "../lazySlide";
import type { ModuleDescriptor } from "../types";

const LargestSlide = lazySlide(() => import("./LargestSlide"), "LargestSlide");
const ReclaimSlide = lazySlide(() => import("./ReclaimSlide"), "ReclaimSlide");
const ScanSlide = lazySlide(() => import("./ScanSlide"), "ScanSlide");
const VolumesSlide = lazySlide(() => import("./VolumesSlide"), "VolumesSlide");

export const diskModule: ModuleDescriptor = {
  id: "disk",
  titleKey: "module.disk",
  descriptionKey: "module.disk.description",
  icon: HardDrive,
  hue: 244,
  slides: [
    {
      id: "volumes",
      titleKey: "disk.slide.volumes",
      subtitleKey: "disk.slide.volumes.subtitle",
      descriptionKey: "disk.slide.volumes.description",
      icon: HardDrive,
      Component: VolumesSlide,
    },
    {
      id: "scan",
      titleKey: "disk.slide.folder",
      subtitleKey: "disk.slide.folder.subtitle",
      descriptionKey: "disk.slide.folder.description",
      icon: FolderTree,
      Component: ScanSlide,
    },
    {
      id: "largest",
      titleKey: "disk.slide.largest",
      subtitleKey: "disk.slide.largest.subtitle",
      descriptionKey: "disk.slide.largest.description",
      icon: FileSearch,
      Component: LargestSlide,
    },
    {
      id: "reclaim",
      titleKey: "disk.slide.reclaim",
      subtitleKey: "disk.slide.reclaim.subtitle",
      descriptionKey: "disk.slide.reclaim.description",
      icon: Recycle,
      Component: ReclaimSlide,
    },
  ],
};
