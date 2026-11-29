export type SlideDirection = -1 | 1;

export interface CarouselPosition {
  active: number;
  previous: number | null;
  direction: SlideDirection;
}

export function normalizeIndex(value: number, count: number): number {
  if (count <= 0) return 0;
  return ((Math.round(value) % count) + count) % count;
}

/** The signed shortest way round the ring from `current` to `target`. */
export function shortestDelta(target: number, current: number, count: number): number {
  if (count <= 0) return 0;
  let delta = (((target - current) % count) + count) % count;
  if (delta > count / 2) delta -= count;
  return delta;
}

export function initialPosition(active: number): CarouselPosition {
  return { active, previous: null, direction: 1 };
}

/**
 * Moves to `target`. An explicit step (arrow key, wing) fixes the direction even across
 * the wrap from last to first, so "next" always slides in from the right; a direct jump
 * takes the shortest way round.
 */
export function advance(
  position: CarouselPosition,
  target: number,
  count: number,
  explicitStep?: number,
): CarouselPosition {
  const next = normalizeIndex(target, count);
  if (count <= 0 || next === position.active) return position;
  const delta =
    explicitStep !== undefined && explicitStep !== 0
      ? explicitStep
      : shortestDelta(next, position.active, count);
  return { active: next, previous: position.active, direction: delta < 0 ? -1 : 1 };
}

export function settle(position: CarouselPosition, leaving: number): CarouselPosition {
  return position.previous === leaving ? { ...position, previous: null } : position;
}

/** Where the dock's position marker sits, as a fraction of the track. */
export function trackFraction(active: number, count: number): number {
  if (count <= 1) return 0;
  return normalizeIndex(active, count) / (count - 1);
}
