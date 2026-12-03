import { invoke } from "@tauri-apps/api/core";
import { setLang, type Lang } from "./i18n";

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
}

const WIDGETS: [string, string][] = [
  ["", "—"],
  ["volume", "Звук"],
  ["mic", "Микрофон"],
  ["timer", "Таймер"],
  ["system", "Система"],
  ["network", "Сеть и VPN"],
  ["clipboard", "Буфер обмена"],
  ["shelf", "Полка для файлов"],
  ["music", "Музыка"],
  ["weather", "Погода"],
  ["clock", "Время"],
  ["limits", "Лимиты Claude"],
  ["sessions", "Сессии Claude"],
  ["github", "GitHub"],
];

const form = document.getElementById("form") as HTMLFormElement;
const status = document.getElementById("status")!;
const field = (name: string) => form.elements.namedItem(name) as HTMLInputElement;
const slots = (side: string) => [...form.querySelectorAll<HTMLSelectElement>(`select[data-side="${side}"]`)];

const cards = document.getElementById("cards")!;
cards.innerHTML = WIDGETS.filter(([v]) => v)
  .map(([v, n]) => `<label class="check"><input type="checkbox" data-card value="${v}" /> ${n}</label>`)
  .join("");
const cardBoxes = () => [...cards.querySelectorAll<HTMLInputElement>("input[data-card]")];

for (const sel of form.querySelectorAll("select[data-side]")) {
  sel.innerHTML = WIDGETS.map(([v, n]) => `<option value="${v}">${n}</option>`).join("");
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
}

field("lang").addEventListener("change", () => applyLang(field("lang").value).catch(() => {}));

const install = document.getElementById("install")!;
let connected = false;

async function showClaude() {
  connected = await invoke<boolean>("claude_status");
  install.textContent = connected ? "Отключить Claude Code" : "Подключить Claude Code";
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
  };
  say("Сохраняю…");
  try {
    await invoke("save_config", { cfg });
    await invoke("set_autostart", { on: field("autostart").checked });
    say("Сохранено");
  } catch (err) {
    say(String(err), true);
  }
});

install.addEventListener("click", async () => {
  const out = document.getElementById("install-out")!;
  out.textContent = connected ? "Отключаю…" : "Подключаю…";
  try {
    out.textContent = await invoke<string>(connected ? "uninstall_claude" : "install_claude");
  } catch (err) {
    out.textContent = String(err);
  }
  await showClaude().catch(() => {});
});

load().catch((err) => say(String(err), true));
