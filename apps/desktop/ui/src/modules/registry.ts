import { autostartModule } from "./autostart/descriptor";
import { diskModule } from "./disk/descriptor";
import { environmentModule } from "./environment/descriptor";
import { packModule } from "./pack/descriptor";
import { assertUniqueIds } from "./resolve";
import { systemModule } from "./system/descriptor";
import type { ModuleDescriptor } from "./types";

/** Every module the application has, in switcher order (Alt+1, Alt+2, …). */
export const MODULES: ReadonlyArray<ModuleDescriptor> = [
  packModule,
  systemModule,
  diskModule,
  environmentModule,
  autostartModule,
];

assertUniqueIds(MODULES);
