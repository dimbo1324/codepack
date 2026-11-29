import type { LucideIcon } from "lucide-react";
import type { ComponentType } from "react";

import type { TranslationKey } from "@/i18n/translate";

export interface SlideDescriptor {
  id: string;
  titleKey: TranslationKey;
  subtitleKey: TranslationKey;
  descriptionKey: TranslationKey;
  icon: LucideIcon;
  Component: ComponentType;
}

/** One workspace of cards. Adding a module means adding one of these to `MODULES`. */
export interface ModuleDescriptor {
  id: string;
  titleKey: TranslationKey;
  descriptionKey: TranslationKey;
  icon: LucideIcon;
  /** The oklch hue the whole palette shifts to while this module is active. Kept within a
   * few degrees of the others so the change is felt rather than seen. */
  hue: number;
  slides: ReadonlyArray<SlideDescriptor>;
}
