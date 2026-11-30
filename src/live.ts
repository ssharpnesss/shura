import type { ActKind, Session } from "./types";

// Live activity: what a working Claude Code session is doing right now.
// Two lines: the last finished action (muted) and the current one with a pixel icon.

const COLORS: Record<ActKind, string[]> = {
  Thinking: ["#ffb27a", "#ff8f8f"],
  Reading: ["#7cc4ff"],
  Editing: ["#39d353"],
  Running: ["#c49bff"],
  Other: ["#d0d0d6"],
};
const TICK = 150;
const SWAP = 140;

export class Live {
  readonly el: HTMLElement;
  private px: HTMLElement[];
  private lastText: HTMLElement;
  private lastMeta: HTMLElement;
  private act: HTMLElement;
  private kind: ActKind = "Thinking";
  private timer = 0;
  private shown = { action: "", last: "" };
  private reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;

  constructor(private onResize: () => void) {
    this.el = document.createElement("div");
    this.el.className = "live";
    this.el.innerHTML = `
      <div class="live-in">
        <div class="live-last"><span class="t"></span><span class="m"></span></div>
        <div class="live-now"><span class="px">${"<i></i>".repeat(9)}</span><span class="act"></span></div>
      </div>`;
    this.px = [...this.el.querySelectorAll<HTMLElement>(".px i")];
    this.lastText = this.el.querySelector(".live-last .t")!;
    this.lastMeta = this.el.querySelector(".live-last .m")!;
    this.act = this.el.querySelector(".act")!;
  }

  /** Natural width of the content, in CSS px. */
  width(): number {
    return (this.el.firstElementChild as HTMLElement).getBoundingClientRect().width;
  }

  update(s: Session) {
    this.kind = s.kind;
    const last = s.last ? `${s.last.text}\u0000${s.last.meta ?? ""}` : "";
    if (last !== this.shown.last) {
      this.shown.last = last;
      this.swap(this.el.querySelector(".live-last")!, () => {
        this.lastText.textContent = s.last?.text ?? "";
        this.lastMeta.textContent = s.last?.meta ?? "";
      });
    }
    if (s.action !== this.shown.action) {
      this.shown.action = s.action;
      this.swap(this.act, () => (this.act.textContent = s.action));
    }
  }

  start() {
    if (this.timer || this.reduced) {
      this.paint();
      return;
    }
    this.paint();
    this.timer = window.setInterval(() => this.paint(), TICK);
  }

  stop() {
    clearInterval(this.timer);
    this.timer = 0;
  }

  /** Blur out, change, blur in; then let the capsule resize to the new text. */
  private swap(node: HTMLElement, change: () => void) {
    if (this.reduced || !node.textContent) {
      change();
      this.onResize();
      return;
    }
    node.classList.add("out");
    setTimeout(() => {
      change();
      node.classList.remove("out");
      this.onResize();
    }, SWAP);
  }

  /** Random 3×3 pattern with 4–6 lit pixels. */
  private paint() {
    const colors = COLORS[this.kind];
    const lit = new Set<number>();
    const n = 4 + Math.floor(Math.random() * 3);
    while (lit.size < n) lit.add(Math.floor(Math.random() * 9));
    const c = colors[Math.floor(Math.random() * colors.length)];
    this.el.style.setProperty("--px", c);
    this.px.forEach((p, i) => p.classList.toggle("on", lit.has(i)));
  }
}

/** The working session that acted most recently, if any. */
export function liveSession(sessions: Session[]): Session | null {
  const working = sessions.filter((s) => s.status === "Working");
  working.sort((a, b) => b.last_event - a.last_event);
  return working[0] ?? null;
}
