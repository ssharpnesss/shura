import type { ActKind, Session } from "./types";
import { Mascot } from "./shura";

const COLORS: Record<ActKind, string> = {
  Thinking: "#ffb27a",
  Reading: "#7cc4ff",
  Editing: "#39d353",
  Running: "#c49bff",
  Other: "#d0d0d6",
};
const SWAP = 140;

export class Live {
  readonly el: HTMLElement;
  private mascot = new Mascot();
  private lastText: HTMLElement;
  private lastMeta: HTMLElement;
  private act: HTMLElement;
  private shown = { action: "", last: "" };
  private reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;

  constructor(private onResize: () => void) {
    this.el = document.createElement("div");
    this.el.className = "live";
    this.el.innerHTML = `
      <div class="live-in">
        <div class="live-last"><span class="t"></span><span class="m"></span></div>
        <div class="live-now"><span class="slot"></span><span class="act"></span></div>
      </div>`;
    this.el.querySelector(".slot")!.replaceWith(this.mascot.el);
    this.lastText = this.el.querySelector(".live-last .t")!;
    this.lastMeta = this.el.querySelector(".live-last .m")!;
    this.act = this.el.querySelector(".act")!;
  }

  width(): number {
    return (this.el.firstElementChild as HTMLElement).getBoundingClientRect().width;
  }

  update(s: Session) {
    this.mascot.set(s.kind);
    this.el.style.setProperty("--px", COLORS[s.kind]);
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
    this.mascot.start();
  }

  stop() {
    this.mascot.stop();
  }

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
}

export function liveSession(sessions: Session[]): Session | null {
  const working = sessions.filter((s) => s.status === "Working");
  working.sort((a, b) => b.last_event - a.last_event);
  return working[0] ?? null;
}
