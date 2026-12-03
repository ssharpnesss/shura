import { locale } from "../i18n.ts";

export type Sky = "sun" | "cloud" | "fog" | "rain" | "snow" | "storm";

export function sky(code: number): Sky {
  if (code <= 1) return "sun";
  if (code <= 3) return "cloud";
  if (code <= 48) return "fog";
  if (code <= 67 || (code >= 80 && code <= 82)) return "rain";
  if (code <= 86) return "snow";
  return "storm";
}

export function hm(d: Date): string {
  return `${d.getHours()}:${String(d.getMinutes()).padStart(2, "0")}`;
}

export function dayLine(d: Date): string {
  return d.toLocaleDateString(locale(), { weekday: "long", day: "numeric", month: "long" });
}
