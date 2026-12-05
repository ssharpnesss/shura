import { invoke } from "@tauri-apps/api/core";
import { setLang, t, type Lang } from "./i18n";
import { esc } from "./cards/util";
import type { ModuleEntry, State } from "./types";

interface Config {
  city: string;
  github_login: string | null;
  port: number;
  limit_threshold: number;
  peek_seconds: number;
  show_over: string[];
  hide_in_fullscreen: boolean;
  left: string[];
  right: string[];
  cards: string[];
  maximized_mode: string;
  maximized_apps: string[];
  lang: string;
  translator: boolean;
  monitor_off: boolean;
  shelf_actions: boolean;
  permission_buttons: boolean;
  clock: { style: string; color: string; h12: boolean };
  modules: ModuleEntry[];
}

/** [widget id, dictionary key for its name]; "" means an empty slot. */
const WIDGETS: [string, string][] = [
  ["", ""],
  ["volume", "card.volume"],
  ["mic", "card.mic"],
  ["timer", "card.timer"],
  ["system", "card.system"],
  ["network", "set.w.network"],
  ["clipboard", "card.clipboard"],
  ["shelf", "set.w.shelf"],
  ["music", "card.music"],
  ["weather", "card.weather"],
  ["clock", "card.clock"],
  ["limits", "set.w.limits"],
  ["sessions", "set.w.sessions"],
  ["github", "card.github"],
];

const form = document.getElementById("form") as HTMLFormElement;
const status = document.getElementById("status")!;
const field = (name: string) => form.elements.namedItem(name) as HTMLInputElement;
const slots = (side: string) => [...form.querySelectorAll<HTMLSelectElement>(`select[data-side="${side}"]`)];

const cards = document.getElementById("cards")!;
const cardBoxes = () => [...cards.querySelectorAll<HTMLInputElement>("input[data-card]")];
const mods = document.getElementById("mods")!;
let modules: ModuleEntry[] = [];

/** Card checkboxes and pod lists: built-in widgets, then modules by title. Keeps what is picked. */
function fillLists(pick: { cards: string[]; left: string[]; right: string[] }) {
  const on = modules.filter((m) => !m.forgotten);
  const name = ([v, k]: [string, string]) => (k ? `<span data-i18n="${k}">${t(k)}</span>` : esc(v));
  const all: [string, string, string][] = [
    ...WIDGETS.map(([v, k]): [string, string, string] => [v, k, name([v, k])]),
    ...on.map((m): [string, string, string] => [`mod:${m.id}`, "", esc(m.title)]),
  ];
  cards.innerHTML = all
    .filter(([v]) => v)
    .map(([v, , label]) => `<label class="check"><input type="checkbox" data-card value="${esc(v)}" /> ${label}</label>`)
    .join("");
  cardBoxes().forEach((b) => (b.checked = pick.cards.includes(b.value)));
  for (const side of ["left", "right"] as const) {
    slots(side).forEach((sel, i) => {
      sel.innerHTML = all
        .map(([v, k, label]) =>
          v ? `<option value="${esc(v)}"${k ? ` data-i18n="${k}"` : ""}>${k ? t(k) : label}</option>` : `<option value="">—</option>`,
        )
        .join("");
      sel.value = pick[side][i] ?? "";
    });
  }
}

const picked = () => ({
  cards: cardBoxes().filter((b) => b.checked).map((b) => b.value),
  left: slots("left").map((s) => s.value),
  right: slots("right").map((s) => s.value),
});

async function showMods() {
  const seen = new Map((await invoke<State>("get_state")).mods.map((m) => [m.id, m.at]));
  const now = Date.now() / 1000;
  const on = modules.filter((m) => !m.forgotten);
  mods.innerHTML = on.length
    ? on
        .map((m) => {
          const at = seen.get(m.id);
          const when = at === undefined ? t("set.modsNever") : t("set.modsSeen", { n: Math.floor((now - at) / 60) });
          return `<div class="mod"><b>${esc(m.title)}</b><span class="muted">${esc(m.id)} · ${when}</span><label class="check"><input type="checkbox" data-quiet="${esc(m.id)}"${m.quiet ? "" : " checked"} /> ${t("set.modsPeek")}</label><button type="button" data-forget="${esc(m.id)}">${t("set.modsForget")}</button></div>`;
        })
        .join("")
    : `<p class="hint">${t("set.modsNone")}</p>`;
}

mods.addEventListener("change", async (e) => {
  const box = e.target as HTMLInputElement;
  const m = modules.find((x) => x.id === box.dataset.quiet);
  if (!m) return;
  try {
    await invoke("set_module_quiet", { id: m.id, quiet: !box.checked });
    m.quiet = !box.checked;
  } catch (err) {
    box.checked = !m.quiet;
    say(String(err), true);
  }
});

mods.addEventListener("click", async (e) => {
  const id = (e.target as HTMLElement).closest<HTMLElement>("[data-forget]")?.dataset.forget;
  const m = modules.find((x) => x.id === id);
  if (!m || !confirm(t("set.modsConfirm", { t: m.title }))) return;
  try {
    await invoke("forget_module", { id: m.id });
    m.forgotten = true;
    fillLists(picked());
    await showMods();
  } catch (err) {
    say(String(err), true);
  }
});

function say(text: string, error = false) {
  status.textContent = text;
  status.className = error ? "error" : "";
}

async function load() {
  const c = await invoke<Config>("get_config");
  field("city").value = c.city;
  field("github_login").value = c.github_login ?? "";
  field("limit_threshold").value = String(c.limit_threshold);
  field("peek_seconds").value = String(c.peek_seconds);
  field("show_over").value = c.show_over.join(", ");
  field("hide_in_fullscreen").checked = c.hide_in_fullscreen;
  field("maximized_mode").value = c.maximized_mode;
  field("maximized_apps").value = c.maximized_apps.join(", ");
  field("port").value = String(c.port);
  field("lang").value = c.lang;
  field("translator").checked = c.translator;
  field("monitor_off").checked = c.monitor_off;
  field("shelf_actions").checked = c.shelf_actions;
  field("permission_buttons").checked = c.permission_buttons;
  field("clock_style").value = c.clock.style;
  field("clock_color").value = c.clock.color;
  field("clock_h12").checked = c.clock.h12;
  await applyLang(c.lang);
  modules = c.modules;
  fillLists(c);
  await showMods();
  field("autostart").checked = await invoke<boolean>("get_autostart");
  await showClaude();
}

async function applyLang(setting: string) {
  const l = await invoke<Lang>("resolve_lang", { setting });
  setLang(l);
  document.documentElement.lang = l;
  document.title = t("set.title");
  for (const el of document.querySelectorAll<HTMLElement>("[data-i18n]")) el.textContent = t(el.dataset.i18n!);
  for (const el of document.querySelectorAll<HTMLElement>("[data-i18n-html]")) el.innerHTML = t(el.dataset.i18nHtml!);
  for (const el of document.querySelectorAll<HTMLInputElement>("[data-i18n-ph]")) el.placeholder = t(el.dataset.i18nPh!);
  install.textContent = connected ? t("set.disconnect") : t("set.connect");
}

field("lang").addEventListener("change", () => applyLang(field("lang").value).catch(() => {}));

const install = document.getElementById("install")!;
let connected = false;

async function showClaude() {
  connected = await invoke<boolean>("claude_status");
  install.textContent = connected ? t("set.disconnect") : t("set.connect");
}

form.addEventListener("submit", async (e) => {
  e.preventDefault();
  const cfg: Config = {
    city: field("city").value.trim(),
    github_login: field("github_login").value.trim() || null,
    limit_threshold: Number(field("limit_threshold").value),
    peek_seconds: Number(field("peek_seconds").value),
    show_over: field("show_over").value.split(",").map((s) => s.trim()).filter(Boolean),
    port: Number(field("port").value),
    hide_in_fullscreen: field("hide_in_fullscreen").checked,
    maximized_mode: field("maximized_mode").value,
    maximized_apps: field("maximized_apps").value.split(",").map((s) => s.trim()).filter(Boolean),
    left: slots("left").map((s) => s.value).filter(Boolean),
    right: slots("right").map((s) => s.value).filter(Boolean),
    cards: cardBoxes().filter((b) => b.checked).map((b) => b.value),
    lang: field("lang").value,
    translator: field("translator").checked,
    monitor_off: field("monitor_off").checked,
    shelf_actions: field("shelf_actions").checked,
    permission_buttons: field("permission_buttons").checked,
    clock: { style: field("clock_style").value, color: field("clock_color").value, h12: field("clock_h12").checked },
    // The backend keeps its own module list; sent only to fill the type.
    modules,
  };
  say(t("set.saving"));
  try {
    await invoke("save_config", { cfg });
    await invoke("set_autostart", { on: field("autostart").checked });
    say(t("set.saved"));
  } catch (err) {
    say(String(err), true);
  }
});

install.addEventListener("click", async () => {
  const out = document.getElementById("install-out")!;
  out.textContent = connected ? t("set.disconnecting") : t("set.connecting");
  try {
    out.textContent = await invoke<string>(connected ? "uninstall_claude" : "install_claude");
  } catch (err) {
    out.textContent = String(err);
  }
  await showClaude().catch(() => {});
});

load().catch((err) => say(String(err), true));
