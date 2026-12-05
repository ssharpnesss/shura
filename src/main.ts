import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { Island, Pod, hold } from "./island";
import { arrange } from "./layout";
import { timerBox } from "./cards/widgets";
import { pause, pomodoro, resume, start, tick, idle } from "./timer";
import { hm } from "./cards/wx";
import { clipClick, translated } from "./cards/reveal";
import { act } from "./cards/actions";
import { setLang } from "./i18n";
import type { CardId, Peek, State } from "./types";

const FLASH = 2;
let state: State | null = null;
let pods: Pod[] = [];
let podKey = "";
let peekSeconds = 4;

let ready = false;
const island = new Island(document.getElementById("island")!, relayout, () => invoke("show_settings").catch(() => {}));
ready = true;

function relayout() {
  if (!ready) return;
  const r = arrange(
    document.documentElement.clientWidth,
    island.size,
    pods.filter((p) => p.id.startsWith("L")).map((p) => p.size()),
    pods.filter((p) => p.id.startsWith("R")).map((p) => p.size()),
  );
  const rects = [{ id: "main", rect: r.main }];
  for (const [side, list] of [["L", r.left], ["R", r.right]] as const) {
    pods
      .filter((p) => p.id.startsWith(side))
      .forEach((p, i) => {
        const b = list[i];
        Object.assign(p.el.style, { left: `${b.x}px`, width: `${b.w}px`, height: `${b.h}px` });
        rects.push({ id: p.id, rect: b });
      });
  }
  invoke("set_hit_rects", { rects }).catch(() => {});
}

function syncPods(s: State) {
  const key = `${s.left.join()}|${s.right.join()}`;
  if (key === podKey) return;
  podKey = key;
  pods.forEach((p) => p.el.remove());
  pods = [
    ...s.left.map((c, i) => new Pod(`L${i}`, c, relayout)),
    ...s.right.map((c, i) => new Pod(`R${i}`, c, relayout)),
  ];
  pods.forEach((p) => document.body.append(p.el));
}

function render() {
  if (!state) return;
  setLang(state.lang);
  syncPods(state);
  island.setState(state);
  pods.forEach((p) => p.setState(state!));
  relayout();
}

function peek(card: CardId, seconds: number) {
  // A side pod is too small for permission buttons.
  const asking = card === "sessions" && !!state?.asks.length;
  const pod = asking ? undefined : pods.find((p) => p.card === card);
  if (pod) pod.peek(seconds);
  else island.peek(card, seconds);
}

const hovered = () => island.hover || pods.some((p) => p.hover);

listen<State>("state", (e) => {
  state = e.payload;
  render();
});

listen<Partial<State>>("patch", (e) => {
  if (!state) return;
  const prev = state.audio;
  state = { ...state, ...e.payload };
  const a = e.payload.audio;
  if (a && prev.outputs.length && !hovered()) {
    if (a.volume !== prev.volume || a.muted !== prev.muted) peek("volume", FLASH);
    else if (a.mic_muted !== prev.mic_muted) peek("mic", FLASH);
  }
  render();
});

listen<string | null>("hover", (e) => {
  island.setHover(e.payload === "main");
  pods.forEach((p) => p.setHover(e.payload === p.id));
});

listen<boolean>("thin", (e) => {
  if (e.payload === document.body.classList.contains("thin")) return;
  document.body.classList.toggle("thin", e.payload);
  island.reflow();
  relayout();
});

listen<Peek>("peek", (e) => {
  peekSeconds = e.payload.seconds;
  peek(e.payload.card, e.payload.seconds);
});

invoke<State>("get_state")
  .then((s) => {
    state = s;
    render();
  })
  .catch(() => {});

window.addEventListener("resize", relayout);

getCurrentWebview()
  .onDragDropEvent((e) => {
    if (e.payload.type === "enter") peek("shelf", peekSeconds);
    if (e.payload.type === "drop" && e.payload.paths.length) {
      invoke("shelf_add", { paths: e.payload.paths }).catch(() => {});
      peek("shelf", FLASH);
    }
  })
  .catch(() => {});

function beep() {
  const ctx = new AudioContext();
  [0, 0.25, 0.5].forEach((at) => {
    const o = ctx.createOscillator();
    const g = ctx.createGain();
    o.frequency.value = 880;
    g.gain.setValueAtTime(0.15, ctx.currentTime + at);
    g.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + at + 0.2);
    o.connect(g).connect(ctx.destination);
    o.start(ctx.currentTime + at);
    o.stop(ctx.currentTime + at + 0.2);
  });
  setTimeout(() => ctx.close(), 1500);
}

let minute = "";

setInterval(() => {
  const m = hm(new Date());
  if (m !== minute) {
    minute = m;
    render();
  }
  if (!timerBox.t.running) return;
  const r = tick(timerBox.t, Date.now());
  timerBox.t = r.timer;
  if (r.done) {
    if (r.done === "timer") timerBox.doneAt = Date.now();
    beep();
    peek("timer", peekSeconds);
  }
  render();
}, 1000);

const TIMER: Record<string, (arg: string) => void> = {
  "t-start": (m) => (timerBox.t = start(Number(m) * 60, Date.now())),
  "t-pomo": () => (timerBox.t = pomodoro(Date.now())),
  "t-pause": () => (timerBox.t = pause(timerBox.t, Date.now())),
  "t-resume": () => (timerBox.t = resume(timerBox.t, Date.now())),
  "t-reset": () => (timerBox.t = idle()),
};

const ACT: Record<string, (arg: string) => Promise<unknown>> = {
  mute: () => invoke("toggle_mute"),
  mic: () => invoke("toggle_mic"),
  out: (id) => invoke("set_output", { id }),
  clip: (i) => invoke("clip_copy", { index: Number(i) }),
  "shelf-rm": (path) => invoke("shelf_remove", { path }),
  "shelf-clear": () => invoke("shelf_remove", { path: null }),
  "monitor-off": () => invoke("monitor_off"),
  mod: (arg) => {
    const i = arg.indexOf("/");
    return invoke("module_click", { id: arg.slice(0, i), button: arg.slice(i + 1) });
  },
};

document.addEventListener("click", (e) => {
  const t = e.target as HTMLElement;
  const m = t.closest<HTMLElement>("[data-media]");
  if (m) invoke("media_control", { cmd: m.dataset.media }).catch(() => {});
  const a = t.closest<HTMLElement>("[data-act]");
  if (!a) return;
  const name = a.dataset.act!;
  const arg = a.dataset.arg ?? "";
  if (name === "shelf-more") {
    if (act.busy) return;
    act.path = act.path === arg ? null : arg;
    act.error = null;
    render();
    return;
  }
  if (name === "shelf-do") {
    shelfDo(arg);
    return;
  }
  if (name === "perm") {
    const [id, choice] = arg.split(":");
    invoke("answer_permission", { id: Number(id), choice }).catch(() => {});
    return;
  }
  if (name === "update") {
    invoke("install_update").catch(() => {});
    return;
  }
  if (name === "tr") {
    translateClip(Number(arg));
    return;
  }
  if (name === "tr-copy") {
    const tr = translated.get(state?.clips[Number(arg)] ?? "");
    if (!tr || tr === "…" || tr.startsWith("⚠ ")) return;
    invoke("copy_text", { text: tr }).catch(() => {});
    a.classList.add("copied");
    return;
  }
  if (name === "clip" && clipClick(state?.clips[Number(arg)] ?? "") === "reveal") {
    render();
    return;
  }
  if (TIMER[name]) {
    TIMER[name](arg);
    render();
  } else ACT[name]?.(arg).catch(() => {});
  if (name === "clip") a.classList.add("copied");
});

async function translateClip(index: number) {
  const text = state?.clips[index];
  if (!text || translated.get(text) === "…") return;
  translated.set(text, "…");
  render();
  let out: string;
  try {
    out = await invoke<string>("translate_clip", { index });
  } catch (e) {
    out = `⚠ ${e}`;
  }
  if (translated.has(text)) translated.set(text, out);
  render();
}

async function shelfDo(action: string) {
  if (!act.path || act.busy) return;
  act.busy = true;
  act.error = null;
  render();
  try {
    await invoke("shelf_action", { path: act.path, action });
    act.path = null;
  } catch (e) {
    act.error = String(e);
  }
  act.busy = false;
  render();
}

document.addEventListener("input", (e) => {
  const t = e.target as HTMLInputElement;
  if (!t.matches("[data-vol]")) return;
  t.style.setProperty("--v", `${t.value}%`);
  invoke("set_volume", { value: Number(t.value) / 100 }).catch(() => {});
});

document.addEventListener("pointerdown", (e) => {
  const t = e.target as HTMLElement;
  if (t.matches("[data-vol]")) hold(t);
  const tile = t.closest<HTMLElement>(".tile[data-path]");
  if (tile && !t.closest(".x, .more") && e.button === 0) {
    e.preventDefault();
    invoke("shelf_drag", { path: tile.dataset.path }).catch(() => {});
  }
});

document.addEventListener("pointerup", () => {
  hold(null);
  render();
});

if (import.meta.env.DEV) {
  (window as any).__fake = () => {
    const t = Math.floor(Date.now() / 1000);
    state = {
      weather: { value: { temp: -5.9, code: 3, min: -6.2, max: -3.1, hourly: [{ time: "22:00", temp: -5.9, code: 3 }, { time: "23:00", temp: -6, code: 3 }, { time: "00:00", temp: -6.2, code: 71 }, { time: "01:00", temp: -6.4, code: 71 }] }, error: null },
      github: {
        value: {
          total: 333,
          weeks: Array.from({ length: 53 }, (_, i) => Array.from({ length: 7 }, (_, j) => ((i * 7 + j) * 37) % 11 > 6 ? ((i + j) % 4) + 1 : 0)),
          current_streak: 6,
          longest_streak: 11,
          login: "ssharpnesss",
          avatar_url: "",
        },
        error: null,
      },
      media: { title: "Billie Jean (Long Version)", artist: "Michael Jackson", playing: true, art: null, position: 84, duration: 291, updated: Date.now(), app: "Spotify" },
      limits: { five_hour: { used_percentage: 62.4, resets_at: t + 6500 }, seven_day: { used_percentage: 83, resets_at: t + 300000 } },
      limits_error: null,
      sessions: [
        { id: "a", cwd: "C:\\Users\\me\\Desktop\\shura", status: "WaitingUser", started: t - 1500, last_event: t, kind: "Thinking", action: "Думает", last: null, title: "Редактирование shura на рабочем столе" },
        { id: "b", cwd: "C:\\code\\bot", status: "Working", started: t - 300, last_event: t, kind: "Reading", action: "Читает app-sidebar.tsx", last: { text: "Прочитал dropdown-menu.tsx", meta: "257 строк" }, title: null },
      ],
      threshold: 80,
      audio: { volume: 0.42, muted: false, output: "a", outputs: [{ id: "a", name: "Динамики" }, { id: "b", name: "Наушники" }], mic: true, mic_muted: false, mic_users: ["Discord"] },
      sys: { cpu: 23, ram_used: 10e9, ram_total: 17e9, gpu: { name: "GeForce GTX 1650", load: 41, temp: 64, vram_used: 2e9, vram_total: 4.29e9 }, battery: null },
      net: { vpn: "need_vpn_tun", proxy: null, down: 1_250_000, up: 84_000, online: true },
      clips: ["git commit -m \"feat: pods\"", "https://github.com/ssharpnesss/shura", "Привет! Как дела?"],
      shelf: [{ path: "C:\\a\\report.pdf", name: "report.pdf", dir: false }, { path: "C:\\a\\shots", name: "shots", dir: true }],
      left: ["volume", "mic"],
      cards: ["sessions", "music", "weather", "clipboard"],
      lang: "ru",
      translator: true,
      monitor_off: true,
      shelf_actions: true,
      clock: { style: "flip", color: "#ffffff", h12: false },
      update: null,
      asks: [],
      mods: [],
      modules: [],
      right: ["weather", "clock", "timer"],
    };
    render();
  };
  (window as any).__island = island;
}
