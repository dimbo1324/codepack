import type { Language } from "@/api/types";

const BYTE_UNITS: Record<Language, readonly string[]> = {
  en: ["B", "KB", "MB", "GB", "TB"],
  ru: ["Б", "КБ", "МБ", "ГБ", "ТБ"],
};
const RATE_SUFFIX: Record<Language, string> = { en: "/s", ru: "/с" };
const BYTE_BASE = 1024;
const SECONDS_PER_MINUTE = 60;
const SECONDS_PER_HOUR = 3600;
const MS_PER_SECOND = 1000;

const locale = (language: Language) => (language === "ru" ? "ru-RU" : "en-US");

/** Binary units, mirroring `homedeck_tokens::format_bytes`: same base, two decimals, whole
 * bytes truncated, so the window and the bundle's reports quote one number one way. Only
 * the unit follows the interface language; reports keep the Latin units (I4). */
export function formatBytes(size: number, language: Language = "en"): string {
  const units = BYTE_UNITS[language];
  let value = size;
  for (let index = 0; index < units.length; index += 1) {
    if (value < BYTE_BASE || index === units.length - 1) {
      return index === 0
        ? `${Math.trunc(value)} ${units[index]}`
        : `${value.toFixed(2)} ${units[index]}`;
    }
    value /= BYTE_BASE;
  }
  return `${size} ${units[0]}`;
}

export function formatCount(value: number, language: Language): string {
  return new Intl.NumberFormat(locale(language)).format(value);
}

/** A value already on the 0–100 scale, with one decimal. */
export function formatPercent(value: number, language: Language): string {
  return new Intl.NumberFormat(locale(language), {
    style: "percent",
    maximumFractionDigits: 1,
  }).format(value / 100);
}

export function formatRate(bytesPerSecond: number, language: Language = "en"): string {
  return `${formatBytes(bytesPerSecond, language)}${RATE_SUFFIX[language]}`;
}

export function formatCompact(value: number, language: Language): string {
  return new Intl.NumberFormat(locale(language), {
    notation: "compact",
    maximumFractionDigits: 1,
  }).format(value);
}

/** `m:ss`, or `h:mm:ss` past an hour. */
export function formatDuration(milliseconds: number): string {
  const total = Math.max(0, Math.floor(milliseconds / MS_PER_SECOND));
  const seconds = total % SECONDS_PER_MINUTE;
  const minutes = Math.floor(total / SECONDS_PER_MINUTE) % SECONDS_PER_MINUTE;
  const hours = Math.floor(total / SECONDS_PER_HOUR);
  const pad = (part: number) => String(part).padStart(2, "0");
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(seconds)}` : `${minutes}:${pad(seconds)}`;
}

const RELATIVE_UNITS: [Intl.RelativeTimeFormatUnit, number][] = [
  ["second", 60],
  ["minute", 60],
  ["hour", 24],
  ["day", 7],
  ["week", 4.348],
  ["month", 12],
  ["year", Number.POSITIVE_INFINITY],
];

/** Secondary rendering only, shown next to the exact UTC moment, never instead of it. */
export function formatRelativeTime(unixSeconds: number, language: Language, nowMs = Date.now()) {
  const formatter = new Intl.RelativeTimeFormat(locale(language), { numeric: "auto" });
  let delta = unixSeconds - nowMs / MS_PER_SECOND;
  for (const [unit, step] of RELATIVE_UNITS) {
    if (Math.abs(delta) < step) return formatter.format(Math.round(delta), unit);
    delta /= step;
  }
  return formatter.format(Math.round(delta), "year");
}

/** `YYYY-MM-DD HH:MM:SS UTC`: the full moment, with its zone stated. */
export function formatUnixUtc(unixSeconds: number): string {
  const iso = new Date(unixSeconds * MS_PER_SECOND).toISOString();
  return `${iso.slice(0, 10)} ${iso.slice(11, 19)} UTC`;
}

export function percent(part: number, whole: number): number {
  if (whole <= 0) return 0;
  return Math.min(100, Math.max(0, (part / whole) * 100));
}
