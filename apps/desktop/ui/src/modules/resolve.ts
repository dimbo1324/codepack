// Pure lookups over the module registry, kept apart from the registry itself so they can
// be tested against any list of descriptors.

export interface ModuleShape {
  id: string;
  slides: ReadonlyArray<{ id: string }>;
}

export interface ActiveLocation<M extends ModuleShape> {
  module: M;
  moduleIndex: number;
  slideIndex: number;
}

export function resolveActive<M extends ModuleShape>(
  modules: ReadonlyArray<M>,
  activeModule: string,
  slideByModule: Readonly<Record<string, string>>,
): ActiveLocation<M> {
  const found = modules.findIndex((module) => module.id === activeModule);
  const moduleIndex = found === -1 ? 0 : found;
  const module = modules[moduleIndex];
  if (!module) throw new Error("The module registry is empty.");
  return { module, moduleIndex, slideIndex: slideIndexOf(module, slideByModule[module.id]) };
}

export function slideIndexOf(module: ModuleShape, slideId: string | undefined): number {
  if (slideId === undefined) return 0;
  const index = module.slides.findIndex((slide) => slide.id === slideId);
  return index === -1 ? 0 : index;
}

export function slideIdAt(module: ModuleShape, index: number): string {
  return module.slides[index]?.id ?? module.slides[0]?.id ?? "";
}

/** Two-digit ordinal shown on cards and in the dock: `01`, `02`, … */
export function ordinal(index: number): string {
  return String(index + 1).padStart(2, "0");
}

export function assertUniqueIds(modules: ReadonlyArray<ModuleShape>): void {
  const seen = new Set<string>();
  for (const module of modules) {
    if (seen.has(module.id)) throw new Error(`Duplicate module id: ${module.id}`);
    seen.add(module.id);
    const slides = new Set<string>();
    for (const slide of module.slides) {
      if (slides.has(slide.id)) throw new Error(`Duplicate slide id ${slide.id} in ${module.id}`);
      slides.add(slide.id);
    }
  }
}
