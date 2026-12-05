import type { CardId, State } from "./types";
import { t } from "./i18n";
import { sessions } from "./cards/sessions";
import { limits } from "./cards/limits";
import { music } from "./cards/music";
import { github } from "./cards/github";
import { weather } from "./cards/weather";
import { time } from "./cards/clock";
import { clipboard, mic, network, shelf, system, timer, timerBox, volume } from "./cards/widgets";
import { PILLS } from "./cards/pills";
import { Live, liveSession } from "./live";
import { renderHalftone } from "./cards/halftone";
import { Mascot, compactState } from "./shura";
import { clock, progress } from "./cards/progress";
import { left } from "./timer";
import type { Size } from "./layout";
import { enabled, pickCard, stepCard } from "./cards/order";
import { collapse } from "./cards/reveal";
import { update } from "./cards/update";
import { alive, modCard, modOf, modPill } from "./cards/module";
import { esc, now } from "./cards/util";

export const CARDS: CardId[] = [
  "sessions",
  "limits",
  "music",
  "github",
  "weather",
  "clock",
  "volume",
  "mic",
  "shelf",
  "clipboard",
  "timer",
  "system",
  "network",
];
export const RENDER: Record<CardId, (s: State) => string> = {
  sessions,
  limits,
  music,
  github,
  weather,
  clock: time,
  volume,
  mic,
  shelf,
  clipboard,
  timer,
  system,
  network,
  update,
};

const COLLAPSED = { w: 200, h: 34 };
const EXPANDED = { w: 520, h: 188 };
const LIVE_H = 54;
const LIVE_PAD = 44;
const HOVER_DELAY = 300;
const THIN_H = 5;
const thin = () => document.body.classList.contains("thin");

const html = new WeakMap<Element, string>();
let holding: Element | null = null;

export function hold(el: Element | null) {
  holding = el;
}

export function put(el: Element, h: string): boolean {
  if (html.get(el) === h) return false;
  if (holding && el.contains(holding)) return false;
  html.set(el, h);
  el.innerHTML = h;
  return true;
}

const isMod = (card: string) => card.startsWith("mod:");

/** A card's name: the module's title for module cards. */
export function cardName(card: string, s: State | null): string {
  if (!isMod(card)) return t(`card.${card}`);
  const id = card.slice(4);
  return s?.modules?.find((m) => m.id === id)?.title ?? id;
}

export function renderCard(card: CardId, s: State): string {
  return isMod(card) ? modCard(modOf(s, card), cardName(card, s), now()) : RENDER[card](s);
}

export function pillOf(card: CardId, s: State): string {
  return isMod(card) ? modPill(modOf(s, card), now()) : PILLS[card](s);
}

export function paintCard(el: Element, card: CardId, s: State) {
  if (!put(el, renderCard(card, s))) return;
  const canvas = el.querySelector<HTMLCanvasElement>(".halftone");
  if (canvas) renderHalftone(canvas, Number(canvas.dataset.code));
}

export class Island {
  private card: CardId = "sessions";
  private expanded = false;
  private hovered = false;
  private hoverTimer = 0;
  private peekTimer = 0;
  private state: State | null = null;
  private live: Live;
  private isLive = false;
  private mini = new Mascot();
  private miniOn = false;
  private progTimer = 0;
  size: Size = COLLAPSED;

  constructor(
    private root: HTMLElement,
    private onResize: () => void,
    private onSettings: () => void,
  ) {
    root.innerHTML = `<div class="compact"></div><div class="full"><div class="card"></div><div class="dots"></div><button class="gear" aria-label="${t("island.settings")}">⚙</button></div>`;
    this.live = new Live(() => this.layout());
    root.prepend(this.live.el);
    root.addEventListener(
      "wheel",
      (e) => {
        if (scrollable(e.target as HTMLElement)) return;
        this.step(e.deltaY > 0 ? 1 : -1);
      },
      { passive: true },
    );
    root.addEventListener("click", (e) => {
      const t = e.target as HTMLElement;
      const dot = t.closest<HTMLElement>(".dots [data-card]");
      if (dot) this.show(dot.dataset.card as CardId);
      if (t.closest(".gear")) this.onSettings();
    });
    this.layout();
  }

  get hover() {
    return this.hovered;
  }

  reflow() {
    this.layout();
  }

  setState(s: State) {
    this.state = s;
    this.root.querySelector(".gear")?.setAttribute("aria-label", t("island.settings"));
    this.render();
  }

  setHover(on: boolean) {
    if (on === this.hovered) return;
    this.hovered = on;
    clearTimeout(this.hoverTimer);
    if (on) this.hoverTimer = window.setTimeout(() => this.expand(true), HOVER_DELAY);
    else if (!this.peekTimer) this.expand(false);
  }

  peek(card: CardId, seconds: number) {
    if (this.hovered && this.expanded && this.card !== card) return;
    clearTimeout(this.peekTimer);
    this.peekTimer = window.setTimeout(() => {
      this.peekTimer = 0;
      if (!this.hovered) this.expand(false);
    }, seconds * 1000);
    this.show(card);
    this.expand(true);
  }

  private show(card: CardId) {
    this.card = card;
    this.render();
  }

  private step(d: number) {
    if (!this.expanded) return;
    this.show(stepCard(this.list(), this.card, d) as CardId);
  }

  private list(): CardId[] {
    const s = this.state;
    const on = s?.cards ?? CARDS;
    // While Claude waits for an answer the sessions card stays reachable.
    const want = s?.asks.length ? [...on, "sessions"] : on;
    // Module cards join the rotation once their module has sent something live.
    const mods = s ? on.filter((c) => isMod(c) && alive(modOf(s, c), now())) : [];
    if (!mods.length) return enabled(CARDS, want) as CardId[];
    return [...CARDS.filter((c) => want.includes(c)), ...mods] as CardId[];
  }

  private expand(on: boolean) {
    if (this.expanded === on) return;
    this.expanded = on;
    if (!on && collapse(this.card)) this.render();
    this.layout();
  }

  private layout() {
    const live = this.isLive && !this.expanded && !thin();
    const size = this.expanded
      ? EXPANDED
      : thin()
        ? { w: COLLAPSED.w, h: THIN_H }
        : live
        ? { w: Math.min(EXPANDED.w, Math.max(COLLAPSED.w, Math.ceil(this.live.width()) + LIVE_PAD)), h: LIVE_H }
        : COLLAPSED;
    this.root.classList.toggle("open", this.expanded);
    this.root.classList.toggle("is-live", live);
    if (live) this.live.start();
    else this.live.stop();
    this.syncMini();
    this.syncProgress();
    this.root.style.width = `${size.w}px`;
    this.root.style.height = `${size.h}px`;
    this.size = size;
    this.onResize();
  }

  private render() {
    const s = this.state;
    if (!s) return;
    const cs = compactState(s.sessions, hot(s), s.media.playing);
    const compactEl = this.root.querySelector(".compact")!;
    const fresh = put(compactEl, compact(s, cs !== null));
    this.miniOn = cs !== null;
    if (cs) {
      this.mini.set(cs);
      if (fresh || !this.mini.el.isConnected) compactEl.querySelector(".mascot-slot")?.append(this.mini.el);
    }
    this.syncMini();
    const list = this.list();
    this.card = pickCard(list, this.card, !!this.peekTimer || (this.hovered && this.expanded)) as CardId;
    paintCard(this.root.querySelector(".card")!, this.card, s);
    put(
      this.root.querySelector(".dots")!,
      list.map((c) => `<button data-card="${c}" class="${c === this.card ? "on" : ""}" aria-label="${esc(cardName(c, s))}"></button>`).join(""),
    );
    this.root.dataset.tone = tone(s);
    this.root.dataset.card = this.card;
    artColor(s.media.art).then((c) => document.documentElement.style.setProperty("--art", c ?? "#ff5f8f"));
    this.syncProgress();
    const ls = liveSession(s.sessions);
    if (ls) this.live.update(ls);
    if (!!ls !== this.isLive) {
      this.isLive = !!ls;
      this.layout();
    }
  }

  private syncProgress() {
    const m = this.state?.media;
    const run = this.expanded && this.card === "music" && !!m?.playing && progress(m, Date.now()) !== null;
    if (run && !this.progTimer) this.progTimer = window.setInterval(() => this.paintProgress(), 1000);
    if (!run) {
      clearInterval(this.progTimer);
      this.progTimer = 0;
    }
  }

  private paintProgress() {
    const p = this.state && progress(this.state.media, Date.now());
    const pos = this.root.querySelector(".prog .pos");
    const bar = this.root.querySelector<HTMLElement>(".prog .bar div");
    if (!p || !pos || !bar) return;
    pos.textContent = clock(p.pos);
    bar.style.width = `${(p.pos / p.dur) * 100}%`;
  }

  private syncMini() {
    if (this.miniOn && !this.expanded && !thin() && !this.root.classList.contains("is-live")) this.mini.start();
    else this.mini.stop();
  }
}

const POD = { h: 34, open: { w: 380, h: 188 }, min: 44, pad: 24 };

export class Pod {
  readonly el: HTMLElement;
  private pill: HTMLElement;
  private body: HTMLElement;
  private expanded = false;
  private hovered = false;
  private hoverTimer = 0;
  private peekTimer = 0;
  private state: State | null = null;
  private pillW = POD.min;

  constructor(
    readonly id: string,
    readonly card: CardId,
    private onResize: () => void,
  ) {
    this.el = document.createElement("div");
    this.el.className = "pod";
    this.el.dataset.card = card;
    this.el.innerHTML = `<div class="p-pill"><span class="p-in"></span></div><div class="p-full"><div class="card"></div></div>`;
    this.pill = this.el.querySelector(".p-in")!;
    this.body = this.el.querySelector(".card")!;
  }

  get hover() {
    return this.hovered;
  }

  size(): Size {
    return this.expanded ? POD.open : { w: this.pillW, h: thin() ? THIN_H : POD.h };
  }

  setState(s: State) {
    this.state = s;
    put(this.pill, pillOf(this.card, s));
    if (this.expanded) paintCard(this.body, this.card, s);
    const w = Math.max(POD.min, Math.ceil(this.pill.getBoundingClientRect().width) + POD.pad);
    if (w !== this.pillW) {
      this.pillW = w;
      if (!this.expanded) this.onResize();
    }
  }

  setHover(on: boolean) {
    if (on === this.hovered) return;
    this.hovered = on;
    clearTimeout(this.hoverTimer);
    if (on) this.hoverTimer = window.setTimeout(() => this.expand(true), HOVER_DELAY);
    else if (!this.peekTimer) this.expand(false);
  }

  peek(seconds: number) {
    this.expand(true);
    clearTimeout(this.peekTimer);
    this.peekTimer = window.setTimeout(() => {
      this.peekTimer = 0;
      if (!this.hovered) this.expand(false);
    }, seconds * 1000);
  }

  private expand(on: boolean) {
    if (this.expanded === on) return;
    this.expanded = on;
    if (!on) collapse(this.card);
    this.el.classList.toggle("open", on);
    if (on && this.state) paintCard(this.body, this.card, this.state);
    this.onResize();
  }
}

function scrollable(t: HTMLElement): boolean {
  const box = t.closest<HTMLElement>(".scroll");
  return !!box && box.scrollHeight > box.clientHeight;
}

function compact(s: State, mini: boolean): string {
  const m = s.media;
  const art = m.title
    ? m.art
      ? `<img class="mini-art${m.playing ? " playing" : ""}" src="${m.art}" alt="">`
      : `<span class="note">♪</span>`
    : "";
  const t = timerBox.t;
  const p = s.limits?.five_hour?.used_percentage;
  const right =
    t.running && !s.left.includes("timer") && !s.right.includes("timer")
      ? `<span class="mini-pct">${clock(left(t, Date.now()))}</span>`
      : p == null
        ? ""
        : `<span class="mini-pct">${Math.round(p)}%</span>`;
  return `<span class="side">${art}</span>${mini ? `<span class="mascot-slot"></span>` : ""}<span class="side">${right}</span>`;
}

let artCache: [string, string | null] = ["", null];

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
    const max = Math.max(d[i], d[i + 1], d[i + 2]);
    const min = Math.min(d[i], d[i + 1], d[i + 2]);
    if (max < 40 || min > 225) continue;
    const w = max - min + 1;
    r += d[i] * w;
    gr += d[i + 1] * w;
    b += d[i + 2] * w;
    n += w;
  }
  const color = n ? `hsl(from rgb(${r / n} ${gr / n} ${b / n}) h calc(s * 1.2) max(l, 55))` : null;
  artCache = [art, color];
  return color;
}

function hot(s: State): boolean {
  return [s.limits?.five_hour, s.limits?.seven_day].some((w) => w && w.used_percentage >= s.threshold);
}

function tone(s: State): string {
  const perm = s.sessions.some((x) => x.status === "WaitingPermission");
  const heat = (s.sys.gpu?.temp ?? 0) >= 85;
  return hot(s) || perm || heat ? "warn" : "ok";
}
