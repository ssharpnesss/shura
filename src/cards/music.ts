import { t } from "../i18n.ts";
import type { State } from "../types";
import { empty, esc } from "./util";
import { clock, progress } from "./progress";

const icon = (d: string) => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;
const PREV = icon("M6 5h2v14H6zM20 5v14L9 12z");
const NEXT = icon("M16 5h2v14h-2zM4 5v14l11-7z");
const PLAY = icon("M8 5v14l11-7z");
const PAUSE = icon("M7 5h4v14H7zM13 5h4v14h-4z");

export function music(s: State): string {
  const m = s.media;
  if (!m.title) return empty(t("music.none"));
  const art = m.art ? `<img class="art" src="${m.art}" alt="">` : `<div class="art art-none">♪</div>`;
  const bg = m.art ? `<div class="music-bg" style="background-image: url('${m.art}')"></div>` : "";
  const p = progress(m, Date.now());
  const prog = p
    ? `<div class="prog">
        <span class="pos">${clock(p.pos)}</span>
        <div class="bar"><div style="width: ${(p.pos / p.dur) * 100}%"></div></div>
        <span class="dur">${clock(p.dur)}</span>
      </div>`
    : "";
  return `
    ${bg}
    <div class="music">
      ${art}
      <div class="track">
        <div class="meta"><span class="eq${m.playing ? " on" : ""}">${"<i></i>".repeat(5)}</span><span class="ellipsis">${esc(m.app)}</span></div>
        <div class="title ellipsis">${esc(m.title)}</div>
        <div class="muted ellipsis">${esc(m.artist)}</div>
        ${prog}
        <div class="controls">
          <button data-media="prev" aria-label="${t("music.prev")}">${PREV}</button>
          <button class="play" data-media="toggle" aria-label="${m.playing ? t("music.pause") : t("music.play")}">${m.playing ? PAUSE : PLAY}</button>
          <button data-media="next" aria-label="${t("music.next")}">${NEXT}</button>
        </div>
      </div>
    </div>`;
}
