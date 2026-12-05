import type { ClockCfg } from "../types.ts";
import { esc } from "./util.ts";

type Size = "pod" | "card";

export function clockText(d: Date, h12: boolean): { text: string; ampm: string } {
  const h = d.getHours();
  const m = String(d.getMinutes()).padStart(2, "0");
  if (!h12) return { text: `${h}:${m}`, ampm: "" };
  return { text: `${String(h % 12 || 12).padStart(2, "0")}:${m}`, ampm: h < 12 ? "AM" : "PM" };
}

/** 5×7 dot rows per digit. */
const DOTS: Record<string, string> = {
  "0": "01110100011001110101110011000101110",
  "1": "00100011000010000100001000010001110",
  "2": "01110100010000100010001000100011111",
  "3": "11111000100010000010000011000101110",
  "4": "00010001100101010010111110001000010",
  "5": "11111100001111000001000011000101110",
  "6": "00110010001000011110100011000101110",
  "7": "11111000010001000100010000100001000",
  "8": "01110100011000101110100011000101110",
  "9": "01110100011000101111000010001001100",
};
const COLON_DOTS = "0010100";

const SEGS: Record<string, string> = {
  "0": "abcdef", "1": "bc", "2": "abged", "3": "abgcd", "4": "fgbc",
  "5": "afgcd", "6": "afgedc", "7": "abc", "8": "abcdefg", "9": "abcdfg",
};
const hz = (x: number, y: number) => `${x},${y + 2} ${x + 2},${y} ${x + 14},${y} ${x + 16},${y + 2} ${x + 14},${y + 4} ${x + 2},${y + 4}`;
const vt = (x: number, y: number) => `${x + 2},${y} ${x + 4},${y + 2} ${x + 4},${y + 14} ${x + 2},${y + 16} ${x},${y + 14} ${x},${y + 2}`;
const SEG_PATH: [string, string][] = [
  ["a", hz(2, 0)], ["g", hz(2, 16)], ["d", hz(2, 32)],
  ["f", vt(0, 2)], ["b", vt(16, 2)], ["e", vt(0, 18)], ["c", vt(16, 18)],
];

const dots = (bits: string, cls: string) =>
  `<span class="${cls}">${[...bits].map((b) => (b === "1" ? `<i class="on"></i>` : "<i></i>")).join("")}</span>`;

function seg(ch: string): string {
  const on = SEGS[ch];
  return `<svg class="seg" viewBox="0 0 20 36">${SEG_PATH.map(([k, p]) => `<polygon points="${p}"${on.includes(k) ? ` class="on"` : ""}/>`).join("")}</svg>`;
}

/**
 * Per size: the time on screen, the one before it, and the flip face drawn for them.
 * Within a minute the HTML stays identical, so re-renders do not cut the flip animation.
 */
const last: Record<Size, { text: string; html: string }> = { pod: { text: "", html: "" }, card: { text: "", html: "" } };

function flip(text: string, size: Size): string {
  const was = last[size];
  if (was.text === text) return was.html;
  const html = [...text]
    .map((ch, i) => {
      if (ch === ":") return `<span class="fl-gap"></span>`;
      const go = was.text !== "" && was.text[i] !== ch;
      return `<span class="fl${go ? " go" : ""}">${ch}</span>`;
    })
    .join("");
  last[size] = { text, html };
  return html;
}

/** The clock face in the chosen style; color goes through `--clk`. */
export function face(c: ClockCfg, d: Date, size: Size): string {
  const { text, ampm } = clockText(d, c.h12);
  let body: string;
  if (c.style === "flip") body = flip(text, size);
  else if (c.style === "led") body = [...text].map((ch) => (ch === ":" ? dots(COLON_DOTS, "led col") : dots(DOTS[ch], "led"))).join("");
  else if (c.style === "seg") body = [...text].map((ch) => (ch === ":" ? `<span class="sc"><b></b><b></b></span>` : seg(ch))).join("");
  else body = `<span class="pl">${text}</span>`;
  const ap = ampm ? `<span class="ampm">${ampm}</span>` : "";
  return `<span class="face f-${c.style} s-${size}" style="--clk:${esc(c.color)}">${ap}${body}</span>`;
}
