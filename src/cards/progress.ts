import type { Media } from "../types";

export function progress(
  m: Pick<Media, "position" | "duration" | "updated" | "playing">,
  now: number,
): { pos: number; dur: number } | null {
  if (m.duration <= 0) return null;
  const pos = m.position + (m.playing ? (now - m.updated) / 1000 : 0);
  return { pos: Math.min(m.duration, Math.max(0, pos)), dur: m.duration };
}

export function clock(sec: number): string {
  const t = Math.floor(sec);
  const h = Math.floor(t / 3600);
  const m = Math.floor((t % 3600) / 60);
  const s = String(t % 60).padStart(2, "0");
  return h ? `${h}:${String(m).padStart(2, "0")}:${s}` : `${m}:${s}`;
}
