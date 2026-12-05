import type { State } from "../types";
import { face } from "./face.ts";
import { dayLine } from "./wx";

export function time(s: State): string {
  const d = new Date();
  return `<div class="clk">${face(s.clock, d, "card")}<div class="muted">${dayLine(d)}</div></div>`;
}
