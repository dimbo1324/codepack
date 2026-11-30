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
      icon: HardDrive,
      Component: VolumesSlide,
    },
    {
      id: "scan",
      titleKey: "disk.slide.folder",
      icon: FolderTree,
      Component: ScanSlide,
    },
    {
      id: "largest",
      titleKey: "disk.slide.largest",
      icon: FileSearch,
      Component: LargestSlide,
    },
    {
      id: "reclaim",
      titleKey: "disk.slide.reclaim",
      icon: Recycle,
      Component: ReclaimSlide,
    },
  ],
};
