// When a process counts as heavy. One place, so the tables, the highlighting and the
// explanations quote the same numbers.

/** Share of the whole machine, not of one core. */
export const HEAVY_CPU_PERCENT = 20;
export const HEAVY_MEMORY_BYTES = 1024 ** 3;
export const HEAVY_DISK_BYTES_PER_SECOND = 20 * 1024 ** 2;

const atLeast = (value: number | null, threshold: number) => value !== null && value >= threshold;

export const isHeavyCpu = (percent: number | null) => atLeast(percent, HEAVY_CPU_PERCENT);
export const isHeavyMemory = (bytes: number | null) => atLeast(bytes, HEAVY_MEMORY_BYTES);
export const isHeavyDisk = (bytesPerSecond: number | null) =>
  atLeast(bytesPerSecond, HEAVY_DISK_BYTES_PER_SECOND);
