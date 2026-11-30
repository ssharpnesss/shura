import type { LimitWindow, State } from "../types";
import { duration, empty, now } from "./util";

function row(label: string, w: LimitWindow | null, threshold: number): string {
  if (!w) return `<div class="limit"><span class="muted">${label}</span><span class="muted">нет данных</span></div>`;
  const p = Math.round(w.used_percentage);
  const hot = w.used_percentage >= threshold ? " hot" : "";
  const reset = w.resets_at ? `сброс через ${duration(w.resets_at - now())}` : "";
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
  if (!l) return empty("Лимиты появятся после первого ответа Claude Code");
  return `
    <div class="title">Лимиты Claude</div>
    ${row("5 часов", l.five_hour, s.threshold)}
    ${row("Неделя", l.seven_day, s.threshold)}`;
}
