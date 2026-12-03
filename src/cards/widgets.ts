import type { State } from "../types.ts";
import { empty, esc } from "./util.ts";
import { ICON } from "./icons.ts";
import { clock } from "./progress.ts";
import { idle, left, type Timer } from "../timer.ts";
import { shown, translated } from "./reveal.ts";
import { act, actionsFor } from "./actions.ts";

export const timerBox: { t: Timer; doneAt: number } = { t: idle(), doneAt: 0 };

const pct = (v: number) => `${Math.round(v * 100)}%`;
const gb = (b: number) => (b / 1024 ** 3).toFixed(1);

export function speed(bps: number): string {
  if (bps < 1024) return `${bps} Б/с`;
  if (bps < 1024 ** 2) return `${Math.round(bps / 1024)} КБ/с`;
  return `${(bps / 1024 ** 2).toFixed(1)} МБ/с`;
}

export function volume(s: State): string {
  const a = s.audio;
  if (!a.outputs.length && !a.output) return empty("Нет устройств вывода");
  const outs = a.outputs
    .map((d) => `<button class="chip${d.id === a.output ? " on" : ""}" data-act="out" data-arg="${esc(d.id)}">${esc(d.name)}</button>`)
    .join("");
  return `
    <div class="w-head"><span class="title">Звук</span><span class="muted">${a.muted ? "без звука" : pct(a.volume)}</span></div>
    <div class="vol${a.muted ? " is-muted" : ""}">
      <button class="round" data-act="mute" aria-label="${a.muted ? "Включить звук" : "Выключить звук"}">${a.muted ? ICON.muted : ICON.speaker}</button>
      <input type="range" min="0" max="100" value="${Math.round(a.volume * 100)}" data-vol aria-label="Громкость" style="--v:${Math.round(a.volume * 100)}%">
    </div>
    <div class="chips">${outs}</div>`;
}

export function mic(s: State): string {
  const a = s.audio;
  if (!a.mic) return empty("Микрофон не найден");
  const users = a.mic_users.length ? `Слушают: <b>${a.mic_users.map(esc).join(", ")}</b>` : "Сейчас никто не слушает";
  return `
    <div class="w-head"><span class="title">Микрофон</span></div>
    <div class="mic-row">
      <button class="big-btn${a.mic_muted ? " off" : ""}" data-act="mic" aria-label="${a.mic_muted ? "Включить микрофон" : "Выключить микрофон"}">${a.mic_muted ? ICON.micOff : ICON.mic}</button>
      <div>
        <div class="mic-state">${a.mic_muted ? "Выключен" : "Включён"}</div>
        <div class="muted mic-users${a.mic_users.length ? " live" : ""}">${users}</div>
      </div>
    </div>`;
}

export function shelf(s: State): string {
  const head = `<div class="w-head"><span class="title">Полка</span>${s.shelf.length ? `<button class="link" data-act="shelf-clear">Очистить</button>` : ""}</div>`;
  if (!s.shelf.length) return head + empty("Перетащи сюда файлы, потом забери их в любое окно");
  const items = s.shelf
    .map((f) => {
      const ext = f.dir ? "папка" : (f.name.includes(".") ? f.name.split(".").pop()! : "файл").slice(0, 5);
      return `<div class="tile" data-path="${esc(f.path)}" title="${esc(f.path)}">
        <span class="ext">${esc(ext)}</span><span class="ellipsis">${esc(f.name)}</span>
        ${s.shelf_actions ? `<button class="more${act.path === f.path ? " on" : ""}" data-act="shelf-more" data-arg="${esc(f.path)}" aria-label="Действия">${ICON.more}</button>` : ""}
        <button class="x" data-act="shelf-rm" data-arg="${esc(f.path)}" aria-label="Убрать">${ICON.close}</button>
      </div>`;
    })
    .join("");
  return `${head}<div class="tiles scroll">${items}</div>${shelfActs(s)}`;
}

function shelfActs(s: State): string {
  const f = s.shelf.find((i) => i.path === act.path);
  if (!f) return "";
  const btns = act.busy
    ? `<span class="muted">Делаю…</span>`
    : actionsFor(f.name, f.dir).map((a) => `<button class="chip" data-act="shelf-do" data-arg="${a.id}">${a.label}</button>`).join("");
  const err = act.error ? `<div class="stale ellipsis" title="${esc(act.error)}">${esc(act.error)}</div>` : "";
  return `<div class="acts"><span class="muted ellipsis">${esc(f.name)}</span><div class="chips">${btns}</div>${err}</div>`;
}

export function clipboard(s: State): string {
  const head = `<div class="w-head"><span class="title">Буфер обмена</span><span class="muted">клик показывает, второй копирует</span></div>`;
  if (!s.clips.length) return head + empty("Скопируй текст, и он появится здесь");
  const rows = s.clips
    .map((c, i) => {
      const open = shown.has(c);
      const tr = translated.get(c);
      const btn = open && s.translator ? `<button class="link" data-act="tr" data-arg="${i}">Перевести</button>` : "";
      const out = tr === undefined ? "" : `<button class="clip tr" data-act="tr-copy" data-arg="${i}">${esc(tr)}</button>`;
      return `<div class="clip-row"><button class="clip ellipsis${open ? "" : " hidden"}" data-act="clip" data-arg="${i}">${esc(c.replace(/\s+/g, " ").slice(0, 200))}</button>${btn}</div>${out}`;
    })
    .join("");
  return `${head}<div class="clips scroll">${rows}</div>`;
}

const PHASE = { timer: "Таймер", work: "Помодоро · работа", rest: "Помодоро · перерыв" };

export function timer(_: State): string {
  const t = timerBox.t;
  const now = Date.now();
  if (!t.running) {
    return `
      <div class="w-head"><span class="title">${now - timerBox.doneAt < 15_000 ? "Время вышло" : "Таймер"}</span></div>
      <div class="presets">
        ${[1, 5, 10, 25, 45].map((m) => `<button class="chip" data-act="t-start" data-arg="${m}">${m} мин</button>`).join("")}
      </div>
      <button class="chip pomo" data-act="t-pomo">Помодоро 25 + 5</button>`;
  }
  const paused = t.pausedLeft !== null;
  const l = left(t, now);
  return `
    <div class="w-head"><span class="title">${PHASE[t.phase]}${t.round ? ` ${t.round}` : ""}</span><span class="muted">${paused ? "на паузе" : ""}</span></div>
    <div class="t-row">
      <span class="big t-left" data-timer>${clock(l)}</span>
      <div class="t-btns">
        <button class="chip" data-act="${paused ? "t-resume" : "t-pause"}">${paused ? "Дальше" : "Пауза"}</button>
        <button class="chip" data-act="t-reset">Сброс</button>
      </div>
    </div>
    <div class="t-bar"><div data-timer-bar style="width:${t.total ? (100 * (t.total - l)) / t.total : 0}%"></div></div>`;
}

function meter(label: string, value: string, frac: number, hot = false): string {
  return `<div class="meter${hot ? " hot" : ""}">
    <div class="m-top"><span class="muted">${label}</span><b>${value}</b></div>
    <div class="bar"><div style="width:${Math.min(100, Math.max(0, frac * 100))}%"></div></div>
  </div>`;
}

export function system(s: State): string {
  const y = s.sys;
  if (!y.ram_total) return empty("Собираю данные о системе…");
  const g = y.gpu;
  const parts = [
    meter("Процессор", `${Math.round(y.cpu)}%`, y.cpu / 100, y.cpu >= 90),
    meter("Память", `${gb(y.ram_used)} / ${gb(y.ram_total)} ГБ`, y.ram_used / y.ram_total, y.ram_used / y.ram_total >= 0.9),
  ];
  if (g) {
    parts.push(meter(`GPU · ${esc(g.name)}`, `${g.load}% · ${g.temp}°`, g.load / 100, g.temp >= 85));
    if (g.vram_total) parts.push(meter("Видеопамять", `${gb(g.vram_used)} / ${gb(g.vram_total)} ГБ`, g.vram_used / g.vram_total));
  }
  if (y.battery) parts.push(meter(y.battery.charging ? "Батарея · заряжается" : "Батарея", `${y.battery.percent}%`, y.battery.percent / 100, !y.battery.charging && y.battery.percent <= 15));
  return `<div class="w-head"><span class="title">Система</span>${g && g.temp >= 85 ? `<span class="stale">GPU перегрелась</span>` : ""}${s.monitor_off ? `<button class="link" data-act="monitor-off">Погасить монитор</button>` : ""}</div><div class="meters">${parts.join("")}</div>`;
}

export function network(s: State): string {
  const n = s.net;
  if (!n.online) return empty("Нет подключения к сети");
  const vpn = n.vpn
    ? `<div class="vpn on">${ICON.shield}<span>VPN включён</span><span class="muted ellipsis">${esc(n.vpn)}</span></div>`
    : `<div class="vpn">${ICON.shield}<span>VPN выключен</span></div>`;
  const proxy = n.proxy ? `<div class="muted">Прокси: ${esc(n.proxy)}</div>` : "";
  return `
    <div class="w-head"><span class="title">Сеть</span></div>
    ${vpn}${proxy}
    <div class="speeds">
      <div><span class="muted">Загрузка</span><b>↓ ${speed(n.down)}</b></div>
      <div><span class="muted">Отдача</span><b>↑ ${speed(n.up)}</b></div>
    </div>`;
}

