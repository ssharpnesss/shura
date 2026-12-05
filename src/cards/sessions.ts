import { t } from "../i18n.ts";
import type { Ask, State } from "../types";
import { duration, empty, esc, now } from "./util.ts";

const project = (cwd: string) => cwd.split(/[\\/]/).filter(Boolean).pop() ?? cwd;

export function sessions(s: State): string {
  if (!s.sessions.length) return empty(t("sess.none"));
  const ask = s.asks?.find((a) => s.sessions.some((x) => x.id === a.session));
  let shown = s.sessions.slice(-3);
  const asked = ask && s.sessions.find((x) => x.id === ask.session);
  if (asked && !shown.includes(asked)) shown = [asked, ...shown.slice(1)];
  const rows = shown
    .map(
      (x) => `
      <div class="session ${x.status}">
        <i class="dot"></i>
        <span class="ellipsis" title="${esc(x.cwd)}">${esc(x.title ?? project(x.cwd))}</span>
        <span class="status">${t(`sess.${x.status}`)}</span>
        <span class="muted">${duration(now() - x.started)}</span>
      </div>${ask && x.id === ask.session ? askBlock(ask, s.asks.length - 1) : ""}`,
    )
    .join("");
  return `<div class="title">${t("sess.title")}</div>${rows}`;
}

function askBlock(a: Ask, more: number): string {
  const what = a.detail ? `${a.tool} · ${a.detail}` : a.tool;
  const btn = (choice: string, key: string, on = false) =>
    `<button class="chip${on ? " on" : ""}" data-act="perm" data-arg="${a.id}:${choice}">${t(key)}</button>`;
  return `
      <div class="ask">
        <div class="ellipsis" title="${esc(what)}">${esc(what)}</div>
        <div class="chips">
          ${btn("Allow", "perm.allow", true)}${a.always ? btn("Always", "perm.always") : ""}${btn("Deny", "perm.deny")}
          ${more ? `<span class="muted">${t("perm.more", { n: more })}</span>` : ""}
        </div>
      </div>`;
}
