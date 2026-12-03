import { t } from "../i18n.ts";
import type { LimitWindow, State } from "../types";
import { duration, empty, now } from "./util";

function row(label: string, w: LimitWindow | null, threshold: number): string {
  if (!w) return `<div class="limit"><span class="muted">${label}</span><span class="muted">${t("limits.none")}</span></div>`;
  const p = Math.round(w.used_percentage);
  const hot = w.used_percentage >= threshold ? " hot" : "";
  const reset = w.resets_at ? t("limits.reset", { t: duration(w.resets_at - now()) }) : "";
  return `
    <div class="limit${hot}">
      <span>${label}</span>
      <span class="pct">${p}%</span>
      <div class="bar"><div style="width:${Math.min(100, p)}%"></div></div>
      <span class="muted reset">${reset}</span>
    </div>`;
}

export function limits(s: State): string {
  const l = s.limits;
  if (!l) return empty(s.limits_error ?? t("limits.loading"));
  return `
    <div class="title">${t("limits.title")}</div>
    ${row(t("limits.5h"), l.five_hour, s.threshold)}
    ${row(t("limits.week"), l.seven_day, s.threshold)}`;
}
