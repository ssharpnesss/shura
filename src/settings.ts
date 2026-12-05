import { invoke } from "@tauri-apps/api/core";
import { setLang, t, type Lang } from "./i18n";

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
cards.innerHTML = WIDGETS.filter(([v]) => v)
  .map(([v, k]) => `<label class="check"><input type="checkbox" data-card value="${v}" /> <span data-i18n="${k}"></span></label>`)
  .join("");
const cardBoxes = () => [...cards.querySelectorAll<HTMLInputElement>("input[data-card]")];

for (const sel of form.querySelectorAll("select[data-side]")) {
  sel.innerHTML = WIDGETS.map(([v, k]) => (k ? `<option value="${v}" data-i18n="${k}"></option>` : `<option value="">—</option>`)).join("");
}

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
  cardBoxes().forEach((b) => (b.checked = c.cards.includes(b.value)));
  for (const side of ["left", "right"] as const) slots(side).forEach((sel, i) => (sel.value = c[side][i] ?? ""));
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
