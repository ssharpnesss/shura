import type { State } from "../types";
import { empty, esc } from "./util";

const MONTHS = ["янв", "фев", "мар", "апр", "май", "июн", "июл", "авг", "сен", "окт", "ноя", "дек"];
const WEEKS = 45; // what fits the card; the newest column is on the right

export function github(s: State): string {
  const c = s.github.value;
  if (!c) return empty(s.github.error ?? "Загружаю GitHub…");
  const weeks = c.weeks.slice(-WEEKS);
  const cells = weeks
    .map((w) => `<div class="col">${w.map((l) => `<i class="l${l}"></i>`).join("")}</div>`)
    .join("");
  // Label the column where a month starts.
  let prev = -1;
  const months = weeks
    .map((_, i) => {
      const d = new Date();
      d.setDate(d.getDate() - (weeks.length - 1 - i) * 7);
      const m = d.getMonth();
      const label = m !== prev && i < weeks.length - 2 ? MONTHS[m] : "";
      prev = m;
      return `<span>${label}</span>`;
    })
    .join("");
  return `
    <div class="gh-head">
      <span class="gh-user">
        ${c.avatar_url ? `<img class="avatar" src="${esc(c.avatar_url)}" alt="">` : ""}
        <span class="title">${esc(c.login)}</span>
      </span>
      <span class="muted">${c.total} контрибуций за год</span>
    </div>
    <div class="months" style="--n:${weeks.length}">${months}</div>
    <div class="heat" style="--n:${weeks.length}">${cells}</div>
    <div class="gh-foot">
      <span>Серия: <b>${c.current_streak}</b> дн., рекорд <b>${c.longest_streak}</b></span>
      ${s.github.error ? `<span class="stale">${esc(s.github.error)}</span>` : ""}
    </div>`;
}
