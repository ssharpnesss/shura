export function esc(s: string): string {
  return s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
}

export function empty(text: string): string {
  return `<div class="empty">${esc(text)}</div>`;
}

/** "1 ч 48 мин" / "12 мин" / "3 д 4 ч" */
export function duration(secs: number): string {
  const m = Math.max(0, Math.floor(secs / 60));
  const d = Math.floor(m / 1440);
  const h = Math.floor((m % 1440) / 60);
  if (d > 0) return `${d} д ${h} ч`;
  if (h > 0) return `${h} ч ${m % 60} мин`;
  return `${m} мин`;
}

export const now = () => Math.floor(Date.now() / 1000);
