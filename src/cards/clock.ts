import { dayLine, hm } from "./wx";

export function time(): string {
  const d = new Date();
  return `<div class="clk"><div class="big">${hm(d)}</div><div class="muted">${dayLine(d)}</div></div>`;
}
