import { invoke } from "@tauri-apps/api/core";

interface Config {
  city: string;
  github_login: string | null;
  port: number;
  limit_threshold: number;
  peek_seconds: number;
  show_over: string[];
  hide_in_fullscreen: boolean;
}

const form = document.getElementById("form") as HTMLFormElement;
const status = document.getElementById("status")!;
const field = (name: string) => form.elements.namedItem(name) as HTMLInputElement;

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
  field("port").value = String(c.port);
  field("autostart").checked = await invoke<boolean>("get_autostart");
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

document.getElementById("install")!.addEventListener("click", async () => {
  const out = document.getElementById("install-out")!;
  out.textContent = "Подключаю…";
  try {
    out.textContent = (await invoke<string>("install_claude")) || "Готово";
  } catch (err) {
    out.textContent = String(err);
  }
});

load().catch((err) => say(String(err), true));
