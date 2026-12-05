import type { ModView, State } from "../types.ts";
import { empty, esc } from "./util.ts";
import { t } from "../i18n.ts";

const STALE = 60;

export function modOf(s: State, card: string): ModView | undefined {
  return s.mods?.find((m) => `mod:${m.id}` === card);
}

/** Has a card and its `ttl` has not run out. `now` and `at` are in seconds. */
export function alive(m: ModView | undefined, now: number): boolean {
  const c = m?.card;
  return !!c && (c.ttl === null || now - m!.at <= c.ttl);
}

export function modCard(m: ModView | undefined, title: string, now: number): string {
  const c = m?.card;
  if (!m || !c) return `<div class="w-head"><span class="title">${esc(title)}</span></div>${empty(t("mod.wait"))}`;
  const age = now - m.at;
  const ago = age > STALE ? `<span class="muted">${t("mod.ago", { n: Math.floor(age / 60) })}</span>` : "";
  const buttons = c.buttons.length
    ? `<div class="chips">${c.buttons
        .map((b) => `<button class="chip${m.pressed.includes(b.id) ? " wait" : ""}" data-act="mod" data-arg="${esc(m.id)}/${esc(b.id)}">${esc(b.label)}</button>`)
        .join("")}</div>`
    : "";
  // Buttons sit in the head row: the body below can be full with eight rows.
  const head = `<div class="w-head m-head"><span class="title">${c.icon ? `${esc(c.icon)} ` : ""}${esc(c.title)}</span>${
    ago || buttons ? `<div class="m-side">${ago}${buttons}</div>` : ""
  }</div>`;
  const value = c.value ? `<div class="m-value">${esc(c.value)}</div>` : "";
  const sub = c.sub ? `<div class="muted">${esc(c.sub)}</div>` : "";
  const bar =
    c.progress === null ? "" : `<div class="meter"><div class="bar"><div style="width:${Math.round(c.progress * 100)}%"></div></div></div>`;
  const rows = c.rows.length
    ? `<div class="m-rows">${c.rows.map(([k, v]) => `<span class="muted">${esc(k)}</span><span>${esc(v)}</span>`).join("")}</div>`
    : "";
  return `${head}<div class="m-body">${value}${sub}${bar}${rows}</div>`;
}

/** Icon and short text for a pod; empty when the module has nothing live to show. */
export function modPill(m: ModView | undefined, now: number): string {
  if (!alive(m, now)) return "";
  const c = m!.card!;
  const text = c.pill ?? c.value ?? c.title;
  return `${c.icon ? `<span class="p-ico">${esc(c.icon)}</span>` : ""}<span class="p-txt">${esc(text)}</span>`;
}
