import { t } from "../i18n.ts";
import type { State } from "../types";
import { empty, esc } from "./util";

export function describe(code: number): string {
  if (code === 0) return t("wx.clear");
  if (code <= 2) return t("wx.partly");
  if (code === 3) return t("wx.overcast");
  if (code <= 48) return t("wx.fog");
  if (code <= 57) return t("wx.drizzle");
  if (code <= 67) return t("wx.rain");
  if (code <= 77) return t("wx.snow");
  if (code <= 82) return t("wx.showers");
  if (code <= 86) return t("wx.snowfall");
  return t("wx.storm");
}

const deg = (t: number) => `${Math.round(t)}°`;

export function weather(s: State): string {
  const w = s.weather.value;
  if (!w) return empty(s.weather.error ?? t("wx.loading"));
  const hours = w.hourly
    .map(
      (h, i) => `
      <div class="hour${i === 0 ? " now" : ""}">
        <span>${i === 0 ? t("wx.now") : h.time}</span>
        <b>${deg(i === 0 ? w.temp : h.temp)}</b>
      </div>`,
    )
    .join("");
  return `
    <div class="wx">
      <div class="wx-now">
        <div class="big">${deg(w.temp)}</div>
        <div class="wx-desc"><i></i>${esc(describe(w.code))}</div>
        <div class="muted wx-range">${t("wx.range", { min: deg(w.min), max: deg(w.max) })}</div>
      </div>
      <canvas class="halftone" data-code="${w.code}"></canvas>
    </div>
    <div class="hours">${hours}</div>
    ${s.weather.error ? `<div class="stale">${t("wx.stale", { e: esc(s.weather.error) })}</div>` : ""}`;
}
