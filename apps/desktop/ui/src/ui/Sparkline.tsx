import { sparklinePath } from "@/lib/sparkline";

const WIDTH = 120;
const HEIGHT = 28;

interface SparklineProps {
  /** Percentages, oldest first; a gap where nothing was measured. */
  values: ReadonlyArray<number | null>;
  /** How many samples the full width stands for. */
  capacity: number;
  label: string;
}

export function Sparkline({ values, capacity, label }: SparklineProps) {
  return (
    <svg
      role="img"
      aria-label={label}
      viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
      preserveAspectRatio="none"
      className="h-7 w-full text-accent"
    >
      <line x1="0" y1={HEIGHT - 0.5} x2={WIDTH} y2={HEIGHT - 0.5} className="stroke-line" />
      <path
        d={sparklinePath(values, capacity, WIDTH, HEIGHT)}
        fill="none"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinejoin="round"
        strokeLinecap="round"
        vectorEffect="non-scaling-stroke"
      />
    </svg>
  );
}
