import { t } from "../i18n.ts";
import type { State } from "../types";
import { empty, esc } from "./util.ts";

export function update(s: State): string {
  const u = s.update;
  if (!u) return empty("");
  return `
    <div class="title">${esc(t("upd.title", { v: u.version }))}</div>
    <button class="chip on upd" data-act="update"${u.busy ? " disabled" : ""}>${t(u.busy ? "upd.busy" : "upd.go")}</button>
    ${u.error ? `<div class="stale">${esc(u.error)}</div>` : ""}`;
}
