import { t } from "../i18n.ts";

export function esc(s: string): string {
  return s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
}

export function empty(text: string): string {
  return `<div class="empty">${esc(text)}</div>`;
}

export function duration(secs: number): string {
  const m = Math.max(0, Math.floor(secs / 60));
  const d = Math.floor(m / 1440);
  const h = Math.floor((m % 1440) / 60);
  if (d > 0) return t("dur.dh", { d, h });
  if (h > 0) return t("dur.hm", { h, m: m % 60 });
  return t("dur.m", { m });
}

export const now = () => Math.floor(Date.now() / 1000);
