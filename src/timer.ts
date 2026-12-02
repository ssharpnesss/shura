export type Phase = "timer" | "work" | "rest";

export interface Timer {
  phase: Phase;
  total: number;
  endsAt: number;
  pausedLeft: number | null;
  round: number;
  running: boolean;
}

export const WORK = 25 * 60;
export const REST = 5 * 60;

export const idle = (): Timer => ({ phase: "timer", total: 0, endsAt: 0, pausedLeft: null, round: 0, running: false });

export function start(secs: number, now: number, phase: Phase = "timer", round = 0): Timer {
  return { phase, total: secs, endsAt: now + secs * 1000, pausedLeft: null, round, running: true };
}

export const pomodoro = (now: number) => start(WORK, now, "work", 1);

export function left(t: Timer, now: number): number {
  if (!t.running) return 0;
  if (t.pausedLeft !== null) return t.pausedLeft;
  return Math.max(0, Math.ceil((t.endsAt - now) / 1000));
}

export function pause(t: Timer, now: number): Timer {
  if (!t.running || t.pausedLeft !== null) return t;
  return { ...t, pausedLeft: left(t, now) };
}

export function resume(t: Timer, now: number): Timer {
  if (t.pausedLeft === null) return t;
  return { ...t, endsAt: now + t.pausedLeft * 1000, pausedLeft: null };
}

export function tick(t: Timer, now: number): { timer: Timer; done: Phase | null } {
  if (!t.running || t.pausedLeft !== null || left(t, now) > 0) return { timer: t, done: null };
  if (t.phase === "work") return { timer: start(REST, now, "rest", t.round), done: "work" };
  if (t.phase === "rest") return { timer: start(WORK, now, "work", t.round + 1), done: "rest" };
  return { timer: idle(), done: "timer" };
}
