import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Island } from "./island";
import type { Peek, State } from "./types";

const island = new Island(
  document.getElementById("island")!,
  (rect) => invoke("set_hit_rect", { rect }).catch(() => {}),
  (cmd) => invoke("media_control", { cmd }).catch(() => {}),
  () => invoke("show_settings").catch(() => {}),
);

listen<State>("state", (e) => island.setState(e.payload));
listen<boolean>("hover", (e) => island.setHover(e.payload));
listen<Peek>("peek", (e) => island.peek(e.payload.card, e.payload.seconds));
invoke<State>("get_state").then((s) => island.setState(s)).catch(() => {});

if (import.meta.env.DEV) {
  (window as any).__fake = () => {
    const t = Math.floor(Date.now() / 1000);
    island.setState({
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
        { id: "a", cwd: "C:\\Users\\me\\Desktop\\shura", status: "WaitingUser", started: t - 1500, last_event: t, kind: "Thinking", action: "Думает", last: null },
        { id: "b", cwd: "C:\\code\\bot", status: "Working", started: t - 300, last_event: t, kind: "Reading", action: "Читает app-sidebar.tsx", last: { text: "Прочитал dropdown-menu.tsx", meta: "257 строк" } },
      ],
      threshold: 80,
    });
  };
  (window as any).__island = island;
}
