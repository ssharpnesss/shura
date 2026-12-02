export type Rect = { x: number; y: number; w: number; h: number };
export type Size = { w: number; h: number };

// 8px clear between capsules plus room for both 8px ears (--ear in styles.css).
export const GAP = 24;

export function arrange(width: number, main: Size, left: Size[], right: Size[]): { main: Rect; left: Rect[]; right: Rect[] } {
  const mx = Math.round((width - main.w) / 2);
  let lx = mx - GAP;
  const l = left.map((s) => {
    lx -= s.w;
    const r = { x: lx, y: 0, w: s.w, h: s.h };
    lx -= GAP;
    return r;
  });
  let rx = mx + main.w + GAP;
  const r = right.map((s) => {
    const box = { x: rx, y: 0, w: s.w, h: s.h };
    rx += s.w + GAP;
    return box;
  });
  return { main: { x: mx, y: 0, w: main.w, h: main.h }, left: l, right: r };
}
