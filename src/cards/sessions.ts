import type { SessionStatus, State } from "../types";
import { duration, empty, esc, now } from "./util";

const LABEL: Record<SessionStatus, string> = {
  Working: "работает",
  WaitingUser: "ждёт ответа",
  WaitingPermission: "ждёт разрешения",
};

const project = (cwd: string) => cwd.split(/[\\/]/).filter(Boolean).pop() ?? cwd;

export function sessions(s: State): string {
  if (!s.sessions.length) return empty("Нет активных сессий Claude Code");
  const rows = s.sessions
    .slice(-3)
    .map(
      (x) => `
      <div class="session ${x.status}">
        <i class="dot"></i>
        <span class="ellipsis" title="${esc(x.cwd)}">${esc(x.title ?? project(x.cwd))}</span>
        <span class="status">${LABEL[x.status]}</span>
        <span class="muted">${duration(now() - x.started)}</span>
      </div>`,
    )
    .join("");
  return `<div class="title">Сессии Claude Code</div>${rows}`;
}
