import type { State } from "../types";
import { empty, esc } from "./util";

export function music(s: State): string {
  const m = s.media;
  if (!m.title) return empty("Сейчас ничего не играет");
  const art = m.art ? `<img class="art" src="${m.art}" alt="">` : `<div class="art art-none">♪</div>`;
  return `
    <div class="music">
      ${art}
      <div class="track">
        <div class="title ellipsis">${esc(m.title)}</div>
        <div class="muted ellipsis">${esc(m.artist)}</div>
        <div class="controls">
          <button data-media="prev" aria-label="Предыдущий трек">⏮</button>
          <button data-media="toggle" aria-label="${m.playing ? "Пауза" : "Играть"}">${m.playing ? "⏸" : "▶"}</button>
          <button data-media="next" aria-label="Следующий трек">⏭</button>
        </div>
      </div>
    </div>`;
}
