const FULL = 100;
const INSET = 1;

const round = (value: number) => Math.round(value * 100) / 100;

/**
 * The SVG path of a 0–100 series, newest sample at the right edge, so the line grows in
 * from the right until `capacity` samples exist. An unmeasured sample breaks the line, and
 * a lone one is drawn as a dot-length segment so it stays visible.
 */
export function sparklinePath(
  values: ReadonlyArray<number | null>,
  capacity: number,
  width: number,
  height: number,
): string {
  const step = width / Math.max(1, capacity - 1);
  const offset = width - step * (values.length - 1);
  const segments: string[] = [];
  let run: string[] = [];
  const close = () => {
    if (run.length === 1) segments.push(`M${run[0]} h0.01`);
    else if (run.length > 1) segments.push(`M${run.join(" L")}`);
    run = [];
  };
  values.forEach((value, index) => {
    if (value === null) return close();
    const clamped = Math.min(FULL, Math.max(0, value));
    const y = height - INSET - (clamped / FULL) * (height - INSET * 2);
    run.push(`${round(offset + step * index)},${round(y)}`);
  });
  close();
  return segments.join(" ");
}
