import { describe, expect, it } from "vitest";

import {
  formatBytes,
  formatCompact,
  formatCount,
  formatDuration,
  formatRelativeTime,
  formatUnixUtc,
  percent,
} from "./format";

describe("formatBytes", () => {
  it("truncates whole bytes and uses two decimals above", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(1023)).toBe("1023 B");
    expect(formatBytes(1024)).toBe("1.00 KB");
    expect(formatBytes(1536)).toBe("1.50 KB");
    expect(formatBytes(5 * 1024 * 1024)).toBe("5.00 MB");
  });

  it("stops at the largest unit instead of running off the table", () => {
    expect(formatBytes(1024 ** 5)).toBe("1024.00 TB");
  });
});

describe("formatDuration", () => {
  it("renders m:ss under an hour and h:mm:ss above", () => {
    expect(formatDuration(0)).toBe("0:00");
    expect(formatDuration(65_000)).toBe("1:05");
    expect(formatDuration(3_725_000)).toBe("1:02:05");
  });

  it("never shows a negative clock", () => {
    expect(formatDuration(-5_000)).toBe("0:00");
  });
});

describe("numbers", () => {
  it("groups thousands per language", () => {
    expect(formatCount(12_345, "en")).toBe("12,345");
    expect(formatCount(12_345, "ru").replace(/\s/g, " ")).toBe("12 345");
  });

  it("compacts large counts", () => {
    expect(formatCompact(12_400, "en")).toBe("12.4K");
  });

  it("clamps percentages and survives a zero whole", () => {
    expect(percent(5, 10)).toBe(50);
    expect(percent(20, 10)).toBe(100);
    expect(percent(1, 0)).toBe(0);
  });
});

describe("time", () => {
  it("renders the full UTC moment with its zone", () => {
    expect(formatUnixUtc(0)).toBe("1970-01-01 00:00:00 UTC");
    expect(formatUnixUtc(1_788_000_123)).toMatch(/^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2} UTC$/);
  });

  it("renders relative time against an explicit now", () => {
    const now = 1_000_000_000_000;
    expect(formatRelativeTime(now / 1000 - 120, "en", now)).toBe("2 minutes ago");
    expect(formatRelativeTime(now / 1000 - 3 * 86_400, "en", now)).toBe("3 days ago");
  });
});
