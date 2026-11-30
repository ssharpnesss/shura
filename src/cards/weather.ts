import type { State } from "../types";
import { empty, esc } from "./util";

// WMO weather codes, grouped.
export function describe(code: number): string {
  if (code === 0) return "Ясно";
  if (code <= 2) return "Переменная облачность";
  if (code === 3) return "Пасмурно";
  if (code <= 48) return "Туман";
  if (code <= 57) return "Морось";
  if (code <= 67) return "Дождь";
  if (code <= 77) return "Снег";
  if (code <= 82) return "Ливень";
  if (code <= 86) return "Снегопад";
  return "Гроза";
}

const deg = (t: number) => `${Math.round(t)}°`;

/** The halftone canvas is painted after insertion (see island.ts). */
export function weather(s: State): string {
  const w = s.weather.value;
  if (!w) return empty(s.weather.error ?? "Загружаю погоду…");
  const hours = w.hourly
    .map(
      (h, i) => `
      <div class="hour${i === 0 ? " now" : ""}">
        <span>${i === 0 ? "Сейчас" : h.time}</span>
        <b>${deg(i === 0 ? w.temp : h.temp)}</b>
      </div>`,
    )
    .join("");
  return `
    <div class="wx">
      <div class="wx-now">
        <div class="big">${deg(w.temp)}</div>
        <div class="wx-desc"><i></i>${esc(describe(w.code))}</div>
        <div class="muted wx-range">от ${deg(w.min)} до ${deg(w.max)}</div>
      </div>
      <canvas class="halftone" data-code="${w.code}"></canvas>
    </div>
    <div class="hours">${hours}</div>
    ${s.weather.error ? `<div class="stale">${esc(s.weather.error)}, показаны прошлые данные</div>` : ""}`;
}
