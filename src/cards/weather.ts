import type { State } from "../types";
import { empty, esc } from "./util";

// WMO weather codes, grouped.
function describe(code: number): [string, string] {
  if (code === 0) return ["☀️", "Ясно"];
  if (code <= 2) return ["🌤️", "Переменная облачность"];
  if (code === 3) return ["☁️", "Пасмурно"];
  if (code <= 48) return ["🌫️", "Туман"];
  if (code <= 57) return ["🌦️", "Морось"];
  if (code <= 67) return ["🌧️", "Дождь"];
  if (code <= 77) return ["🌨️", "Снег"];
  if (code <= 82) return ["🌧️", "Ливень"];
  if (code <= 86) return ["🌨️", "Снегопад"];
  return ["⛈️", "Гроза"];
}

const deg = (t: number) => `${Math.round(t)}°`;

export function weather(s: State): string {
  const w = s.weather.value;
  if (!w) return empty(s.weather.error ?? "Загружаю погоду…");
  const [icon, text] = describe(w.code);
  return `
    <div class="weather">
      <span class="weather-icon">${icon}</span>
      <div>
        <div class="big">${deg(w.temp)}</div>
        <div class="muted">${esc(text)}, от ${deg(w.min)} до ${deg(w.max)}</div>
      </div>
    </div>
    ${s.weather.error ? `<div class="stale">${esc(s.weather.error)}, показаны прошлые данные</div>` : ""}`;
}
