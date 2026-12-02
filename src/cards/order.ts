export function enabled(all: readonly string[], on: readonly string[]): string[] {
  const list = all.filter((c) => on.includes(c));
  return list.length ? list : [...all];
}

export function stepCard(list: readonly string[], cur: string, d: number): string {
  const i = list.indexOf(cur);
  if (i < 0) return list[0];
  return list[(i + d + list.length) % list.length];
}

export function pickCard(list: readonly string[], cur: string, hold: boolean): string {
  return hold || list.includes(cur) ? cur : list[0];
}
