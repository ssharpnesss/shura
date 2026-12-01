import type { ActKind, Session } from "./types";

export type MascotState = ActKind | "Done" | "Permission" | "Limit" | "Sleep" | "Music";

export const GRID = { w: 22, h: 15 };

export const PALETTE: Record<string, string> = {
  w: "#ffffff",
  p: "#ff9ad5",
  l: "#b49bff",
  v: "#7b5cff",
  d: "#4b2bd6",
  c: "#7cc4ff",
  k: "#1a0e3d",
  a: "#ffb020",
  r: "#ff4d6d",
  g: "#39d353",
};

type Sprite = string[];
type Place = [sprite: Sprite, row: number, col: number];

const BODY: Sprite = [
  "......w.......",
  "..p...pp...p..",
  "..pl..lp..pl..",
  ".lll.llll.ll..",
  ".lllllvvlllll.",
  ".ckkvvvvvvkkc.",
  ".cvvkvvvvkvvc.",
  ".cvvwvvvvwvvc.",
  ".cvvwvvvvwvvc.",
  ".cdvvvvvvvvdc.",
  "..cdvvvvvvdc..",
  "...d.d..d.d...",
];

const FLICKER: Sprite = [
  ".......w......",
  "...p..pp..p...",
  "..lp..pl..lp..",
  "..ll.llll.lll.",
  ...BODY.slice(4, 11),
  "..d.d..d..d...",
];

const TALL: Sprite = ["..p...ww...p..", "..l...ll...l..", "..ll..ll..ll..", ".llll.lll.lll."];
const LOW: Sprite = ["..............", "..............", "......pp......", "..ll.llll.ll.."];

const FACE: Record<string, Sprite> = {
  normal: BODY.slice(5, 9),
  squint: [".cvvvvvvvvvvc.", ".cvwvvvvvvwvc.", ".cvvwvvvvwvvc.", ".cvwvvvvvvwvc."],
  happy: [".cvvvvvvvvvvc.", ".cvvvvvvvvvvc.", ".cvvwvvvvwvvc.", ".cvwvwvvwvwvc."],
  closed: [".cvvvvvvvvvvc.", ".cvvvvvvvvvvc.", ".cvvvvvvvvvvc.", ".cvkkvvvvkkvc."],
  wide: [".cvkkvvvvkkvc.", ".cvvvvvvvvvvc.", ".cvwwvvvvwwvc.", ".cvwwvvvvwwvc."],
  readR: [".cvvvvvvvvvvc.", ".cvvvvvvvvvvc.", ".cvwwvvvvwwvc.", ".cvwkvvvvwkvc."],
  side: [".ckkvvvvvvkkc.", ".cvvkvvvvkvvc.", ".cvvvwvvvvwvc.", ".cvvvwvvvvwvc."],
};

const PAW_UP: Sprite = ["l", "c"];
const WAVE: Sprite = ["p", "l", "c"];

const BUBBLE = (dots: number): Sprite => [
  ".wwwwww.",
  "wwwwwwww",
  "w" + [0, 1, 2].map((i) => (i < dots ? "kw" : "ww")).join("") + "w",
  "wwwwwwww",
  ".wwwwww.",
  "ww......",
];
const BOOK = (page: number): Sprite => [
  page === 1 ? "....wl.." : "........",
  page === 1 ? "pwwwwlpp" : "pwwwwwwp",
  page === 0 ? "pwkkwkkp" : "pwkkwwwp",
  "pwwwwwwp",
  page === 2 ? "pwkkwkkp" : "pwkkwwwp",
  "pppppppp",
];
const SHEET = (lines: number): Sprite => [
  "wwwwww",
  lines > 0 ? "wkkkkw" : "wwwwww",
  "wwwwww",
  lines > 1 ? "wkkkww" : "wwwwww",
  "wwwwww",
  lines > 2 ? "wkkkkw" : "wwwwww",
  "wwwwww",
];
const PENCIL: Sprite = [".a", "a.", "k."];
const TERM = (cursor: boolean): Sprite => [
  "cccccccc",
  "ckkkkkkc",
  "ckwkkkkc",
  "ckkwkkkc",
  cursor ? "ckwkwwkc" : "ckwkkkkc",
  "ckkkkkkc",
  "cccccccc",
];
const CHECK: Sprite = [".....g", "....gg", "g..gg.", "gggg..", ".gg..."];
const ALERT: Sprite = ["..rrr..", ".rrwrr.", "rrrwrrr", "rrrwrrr", "rrrrrrr", ".rrwrr.", "..rrr.."];
const DOLLAR: Sprite = [".a.", "aaa", "a..", "aaa", "..a", "aaa", ".a."];
const FIRE: Sprite = ["..r...", ".rar.r", "raaarr", ".aaaa."];
const PHONES: Sprite = [
  "..wwwwwwwwww..",
  ".w..........w.",
  "w............w",
  "w............w",
  "w............w",
  "w............w",
  "w............w",
  "pp..........pp",
  "pp..........pp",
  "pp..........pp",
  "pp..........pp",
];
const NOTE: Sprite = [".pp", ".p.", "pp.", "pp."];
const Z: Sprite = ["lllll", "...l.", "..l..", ".l...", "lllll"];

function place(base: Sprite, items: Place[]): Sprite {
  const rows = base.map((r) => [...r]);
  for (const [s, r0, c0] of items)
    s.forEach((row, r) =>
      [...row].forEach((ch, c) => {
        if (ch !== ".") rows[r0 + r][c0 + c] = ch;
      }),
    );
  return rows.map((r) => r.join(""));
}

type Opt = { face?: string; flicker?: boolean; top?: Sprite; parts?: Place[] };

function body({ face = "normal", flicker = false, top, parts = [] }: Opt): Sprite {
  const items: Place[] = [[FACE[face], 5, 0], ...parts];
  if (top) items.unshift([top.map((r) => r.replace(/./g, "-")), 0, 0], [top, 0, 0]);
  return place(flicker ? FLICKER : BODY, items).map((r) => r.replace(/-/g, "."));
}

const EMPTY: Sprite = Array.from({ length: GRID.h }, () => ".".repeat(GRID.w));

const scene = (o: Opt, props: Place[] = [], dy = 0): Sprite => place(EMPTY, [[body(o), 3 + dy, 0], ...props]);

const listen = (dy: number, notes: [number, number][]): Sprite =>
  scene({ face: "happy", flicker: dy !== 0 }, [[PHONES, 1 + dy, 0], ...notes.map(([r, c]): Place => [NOTE, r, c])], dy);

export const FRAMES: Record<MascotState, Sprite[]> = {
  Thinking: [0, 1, 2, 3].map((n) => scene({ face: "squint", flicker: n % 2 === 1 }, [[BUBBLE(n), 0, 14]])),
  Reading: [0, 1, 2].map((n) =>
    scene({ face: n === 1 ? "side" : "readR", flicker: n === 1, parts: [[PAW_UP, 8, 13]] }, [[BOOK(n), 8, 14]]),
  ),
  Editing: [1, 2, 3].map((n) =>
    scene({ flicker: n === 2, parts: [[PAW_UP, n === 2 ? 7 : 8, 13]] }, [
      [SHEET(n), 7, 15],
      [PENCIL, 5 + n * 2, 14],
    ]),
  ),
  Running: [true, false, true, false].map((cur, i) =>
    scene({ face: "side", top: i % 2 ? undefined : TALL, flicker: i === 3 }, [[TERM(cur), 8, 14]]),
  ),
  Other: [
    scene({}),
    scene({ flicker: true }),
    scene({}),
    scene({ face: "closed" }),
  ],
  Done: [
    scene({ face: "happy", parts: [[WAVE, 4, 13]] }, [[CHECK, 1, 15]]),
    scene({ face: "happy", flicker: true, parts: [[PAW_UP, 7, 13]] }, [[CHECK, 1, 15]]),
  ],
  Permission: [
    scene({ face: "wide" }, [[ALERT, 0, 14]]),
    scene({ face: "wide", flicker: true }, [[ALERT, 1, 14]]),
  ],
  Limit: [0, 1, 2].map((n) =>
    scene({ face: "wide", flicker: n === 1 }, [
      [FIRE, 11, 15],
      [DOLLAR, 4 - n, 16 + (n % 2) * 2],
    ]),
  ),
  Music: [
    listen(0, [[10, 15]]),
    listen(-1, [[6, 17], [11, 15]]),
    listen(0, [[2, 19], [7, 17]]),
    listen(-1, [[0, 19], [8, 16]]),
  ],
  Sleep: [
    scene({ face: "closed", top: LOW }, [[Z, 5, 14]]),
    scene({ face: "closed", top: LOW, flicker: true }, [[Z, 5, 14], [Z, 0, 17]]),
  ],
};

export const SPEED: Record<MascotState, number> = {
  Thinking: 380,
  Reading: 520,
  Editing: 260,
  Running: 200,
  Other: 480,
  Done: 400,
  Permission: 420,
  Limit: 320,
  Sleep: 900,
  Music: 340,
};

export function frameAt(state: MascotState, tick: number): string[] {
  const f = FRAMES[state];
  return f[tick % f.length];
}

export function compactState(
  sessions: Session[],
  hot: boolean,
  playing: boolean,
): "Permission" | "Done" | "Limit" | "Music" | "Sleep" | null {
  if (sessions.some((s) => s.status === "WaitingPermission")) return "Permission";
  if (sessions.some((s) => s.status === "WaitingUser")) return "Done";
  if (sessions.length) return null;
  if (hot) return "Limit";
  return playing ? "Music" : "Sleep";
}

export function pixelScale(dpr: number): number {
  return Math.max(1, Math.floor(2 * dpr));
}

export class Mascot {
  readonly el: HTMLCanvasElement;
  private g: CanvasRenderingContext2D;
  private scale: number;
  private state: MascotState = "Other";
  private tick = 0;
  private timer = 0;
  private reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;

  constructor() {
    const dpr = window.devicePixelRatio || 1;
    this.scale = pixelScale(dpr);
    this.el = document.createElement("canvas");
    this.el.className = "mascot";
    this.el.dataset.state = this.state;
    this.el.width = GRID.w * this.scale;
    this.el.height = GRID.h * this.scale;
    this.el.style.width = `${this.el.width / dpr}px`;
    this.el.style.height = `${this.el.height / dpr}px`;
    this.g = this.el.getContext("2d")!;
    this.g.imageSmoothingEnabled = false;
  }

  set(state: MascotState) {
    if (state === this.state) return;
    this.state = state;
    this.el.dataset.state = state;
    if (this.timer) {
      this.stop();
      this.start();
    } else this.draw();
  }

  start() {
    if (this.timer) return;
    this.draw();
    if (this.reduced) return;
    this.timer = window.setInterval(() => {
      this.tick++;
      this.draw();
    }, SPEED[this.state]);
  }

  stop() {
    clearInterval(this.timer);
    this.timer = 0;
  }

  private draw() {
    const f = this.reduced ? FRAMES[this.state][0] : frameAt(this.state, this.tick);
    const s = this.scale;
    this.g.clearRect(0, 0, this.el.width, this.el.height);
    f.forEach((row, y) =>
      [...row].forEach((ch, x) => {
        if (ch === ".") return;
        this.g.fillStyle = PALETTE[ch];
        this.g.fillRect(x * s, y * s, s, s);
      }),
    );
  }
}
