import { type ComponentType, lazy } from "react";

/** A slide whose code is fetched the first time it is shown, so a module the user has not
 * opened yet costs nothing at startup. */
export function lazySlide<Name extends string>(
  load: () => Promise<Record<Name, ComponentType>>,
  name: Name,
) {
  return lazy(() => load().then((loaded) => ({ default: loaded[name] })));
}
