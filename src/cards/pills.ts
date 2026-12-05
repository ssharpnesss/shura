import { t } from "../i18n.ts";
import type { CardId, State } from "../types";
import { ICON } from "./icons";
import { clock } from "./progress";
import { speed, timerBox } from "./widgets";
import { left } from "../timer";
import { face } from "./face.ts";
import { sky } from "./wx";

const txt = (t: string, cls = "") => `<span class="p-txt${cls ? ` ${cls}` : ""}">${t}</span>`;

export const PILLS: Record<CardId, (s: State) => string> = {
  sessions: (s) => {
    const busy = s.sessions.some((x) => x.status === "Working");
    return `<i class="p-dot${busy ? " live" : ""}"></i>${txt(String(s.sessions.length))}`;
  },
  limits: (s) => txt(s.limits?.five_hour ? `${Math.round(s.limits.five_hour.used_percentage)}%` : "—"),
  music: (s) =>
    s.media.title
      ? `${s.media.art ? `<img class="p-art" src="${s.media.art}" alt="">` : `<span class="note">♪</span>`}<span class="eq${s.media.playing ? " on" : ""}">${"<i></i>".repeat(4)}</span>`
      : `<span class="note">♪</span>`,
  github: (s) => `<i class="p-sq"></i>${txt(s.github.value ? t("pill.days", { n: s.github.value.current_streak }) : "—")}`,
  weather: (s) => (s.weather.value ? `${ICON[sky(s.weather.value.code)]}${txt(`${Math.round(s.weather.value.temp)}°`)}` : txt("—")),
  clock: (s) => face(s.clock, new Date(), "pod"),
  volume: (s) => `${s.audio.muted ? ICON.muted : ICON.speaker}${txt(s.audio.muted ? "0%" : `${Math.round(s.audio.volume * 100)}%`)}`,
  mic: (s) =>
    `<span class="${s.audio.mic_muted ? "p-off" : ""}">${s.audio.mic_muted ? ICON.micOff : ICON.mic}</span>${s.audio.mic_users.length ? `<i class="p-dot live"></i>` : ""}`,
  shelf: (s) => `${ICON.tray}${s.shelf.length ? txt(String(s.shelf.length)) : ""}`,
  clipboard: (s) => `${ICON.clipboard}${s.clips.length ? txt(String(s.clips.length)) : ""}`,
  timer: () => {
    const t = timerBox.t;
    return t.running ? `${ICON.timer}${txt(clock(left(t, Date.now())), t.pausedLeft !== null ? "p-dim" : "")}` : ICON.timer;
  },
  system: (s) => {
    const g = s.sys.gpu;
    const hot = g && g.temp >= 85;
    return `${ICON.chip}${txt(`${Math.round(s.sys.cpu)}%`)}${g ? txt(`${g.temp}°`, hot ? "p-hot" : "p-dim") : ""}`;
  },
  update: (s) => txt(s.update ? `↑ ${s.update.version}` : ""),
  network: (s) => `<span class="${s.net.vpn ? "p-on" : "p-off"}">${ICON.shield}</span>${txt(`↓ ${speed(s.net.down)}`, "p-dim")}`,
};
