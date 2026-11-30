import type { CardId, State } from "./types";
import { sessions } from "./cards/sessions";
import { limits } from "./cards/limits";
import { music } from "./cards/music";
import { github } from "./cards/github";
import { weather } from "./cards/weather";
import { esc } from "./cards/util";
import { Live, liveSession } from "./live";
import { renderHalftone } from "./cards/halftone";

export const CARDS: CardId[] = ["sessions", "limits", "music", "github", "weather"];
const RENDER: Record<CardId, (s: State) => string> = { sessions, limits, music, github, weather };
const NAMES: Record<CardId, string> = {
  sessions: "Сессии",
  limits: "Лимиты",
  music: "Музыка",
  github: "GitHub",
  weather: "Погода",
};

const COLLAPSED = { w: 200, h: 34 };
const EXPANDED = { w: 520, h: 188 };
const LIVE_H = 54;
const LIVE_PAD = 44;
const HOVER_DELAY = 300;

export type Rect = { x: number; y: number; w: number; h: number };

export class Island {
  private card: CardId = "sessions";
  private expanded = false;
  private hovered = false;
  private hoverTimer = 0;
  private peekTimer = 0;
  private state: State | null = null;
  private live: Live;
  private isLive = false;

  constructor(
    private root: HTMLElement,
    private onRect: (r: Rect) => void,
    private onMedia: (cmd: string) => void,
    private onSettings: () => void,
  ) {
    root.innerHTML = `<div class="compact"></div><div class="full"><div class="card"></div><div class="dots"></div><button class="gear" aria-label="Настройки">⚙</button></div>`;
    this.live = new Live(() => this.layout());
    root.prepend(this.live.el);
    root.addEventListener("wheel", (e) => this.step(e.deltaY > 0 ? 1 : -1), { passive: true });
    root.addEventListener("click", (e) => {
      const t = e.target as HTMLElement;
      const dot = t.closest<HTMLElement>("[data-card]");
      if (dot) this.show(dot.dataset.card as CardId);
      if (t.closest(".gear")) this.onSettings();
      const m = t.closest<HTMLElement>("[data-media]");
      if (m) this.onMedia(m.dataset.media!);
    });
    this.layout();
  }

  setState(s: State) {
    this.state = s;
    this.render();
  }

  /** From Rust: cursor entered / left the capsule. */
  setHover(on: boolean) {
    this.hovered = on;
    clearTimeout(this.hoverTimer);
    if (on) this.hoverTimer = window.setTimeout(() => this.expand(true), HOVER_DELAY);
    else if (!this.peekTimer) this.expand(false);
  }

  peek(card: CardId, seconds: number) {
    this.show(card);
    this.expand(true);
    clearTimeout(this.peekTimer);
    this.peekTimer = window.setTimeout(() => {
      this.peekTimer = 0;
      if (!this.hovered) this.expand(false);
    }, seconds * 1000);
  }

  private show(card: CardId) {
    this.card = card;
    this.render();
  }

  private step(d: number) {
    if (!this.expanded) return;
    const i = (CARDS.indexOf(this.card) + d + CARDS.length) % CARDS.length;
    this.show(CARDS[i]);
  }

  private expand(on: boolean) {
    if (this.expanded === on) return;
    this.expanded = on;
    this.layout();
  }

  private layout() {
    const live = this.isLive && !this.expanded;
    const size = this.expanded
      ? EXPANDED
      : live
        ? { w: Math.min(EXPANDED.w, Math.max(COLLAPSED.w, Math.ceil(this.live.width()) + LIVE_PAD)), h: LIVE_H }
        : COLLAPSED;
    this.root.classList.toggle("open", this.expanded);
    this.root.classList.toggle("is-live", live);
    if (live) this.live.start();
    else this.live.stop();
    this.root.style.width = `${size.w}px`;
    this.root.style.height = `${size.h}px`;
    // Report the target box right away so clicks land while the morph runs.
    const x = (document.documentElement.clientWidth - size.w) / 2;
    this.onRect({ x, y: 0, w: size.w, h: size.h });
  }

  private render() {
    const s = this.state;
    if (!s) return;
    this.root.querySelector(".compact")!.innerHTML = compact(s);
    this.root.querySelector(".card")!.innerHTML = RENDER[this.card](s);
    this.root.querySelector(".dots")!.innerHTML = CARDS.map(
      (c) => `<button data-card="${c}" class="${c === this.card ? "on" : ""}" aria-label="${NAMES[c]}"></button>`,
    ).join("");
    this.root.dataset.tone = tone(s);
    this.root.dataset.card = this.card;
    const canvas = this.root.querySelector<HTMLCanvasElement>(".halftone");
    if (canvas) renderHalftone(canvas, Number(canvas.dataset.code));
    artColor(s.media.art).then((c) => this.root.style.setProperty("--art", c ?? "#ff5f8f"));
    const ls = liveSession(s.sessions);
    if (ls) this.live.update(ls);
    if (!!ls !== this.isLive) {
      this.isLive = !!ls;
      this.layout();
    }
  }
}

function compact(s: State): string {
  const m = s.media;
  const left = m.title
    ? m.art
      ? `<img class="mini-art${m.playing ? " playing" : ""}" src="${m.art}" alt="">`
      : `<span class="note">♪</span>`
    : "";
  const waiting = s.sessions.some((x) => x.status !== "Working");
  const p = s.limits?.five_hour?.used_percentage;
  const right = p == null ? "" : `<span class="mini-pct">${Math.round(p)}%</span>`;
  return `<span class="side">${left}</span>${waiting ? `<i class="ping" title="${esc("Claude ждёт")}"></i>` : ""}<span class="side">${right}</span>`;
}

let artCache: [string, string | null] = ["", null];

/** Average colour of the cover, brightened so it reads as a glow. */
async function artColor(art: string | null): Promise<string | null> {
  if (!art) return null;
  if (artCache[0] === art) return artCache[1];
  const img = new Image();
  img.src = art;
  try {
    await img.decode();
  } catch {
    return null;
  }
  const c = document.createElement("canvas");
  c.width = c.height = 16;
  const g = c.getContext("2d")!;
  g.drawImage(img, 0, 0, 16, 16);
  const d = g.getImageData(0, 0, 16, 16).data;
  let [r, gr, b, n] = [0, 0, 0, 0];
  for (let i = 0; i < d.length; i += 4) {
    // Skip near-black and near-white pixels: they wash the colour out.
    const max = Math.max(d[i], d[i + 1], d[i + 2]);
    const min = Math.min(d[i], d[i + 1], d[i + 2]);
    if (max < 40 || min > 225) continue;
    const w = max - min + 1; // favour saturated pixels
    r += d[i] * w;
    gr += d[i + 1] * w;
    b += d[i + 2] * w;
    n += w;
  }
  const color = n ? `hsl(from rgb(${r / n} ${gr / n} ${b / n}) h calc(s * 1.2) max(l, 55))` : null;
  artCache = [art, color];
  return color;
}

/** Glow colour: amber when something needs attention. */
function tone(s: State): string {
  const hot = [s.limits?.five_hour, s.limits?.seven_day].some((w) => w && w.used_percentage >= s.threshold);
  const perm = s.sessions.some((x) => x.status === "WaitingPermission");
  return hot || perm ? "warn" : "ok";
}
