export type Lang = "ru" | "en";

export const dict: Record<Lang, Record<string, string>> = {
  ru: {},
  en: {},
};

let current: Lang = "ru";

export function setLang(l: Lang): void {
  current = l;
}

export function getLang(): Lang {
  return current;
}

/** Text for `key` in the current language; `{name}` placeholders filled from `vars`. Unknown key → the key itself. */
export function t(key: string, vars?: Record<string, string | number>): string {
  const s = dict[current][key] ?? key;
  return vars ? s.replace(/\{(\w+)\}/g, (m, k) => (k in vars ? String(vars[k]) : m)) : s;
}

/** Word form for `n`: ru [one, few, many], en [one, other]. */
export function plural(n: number, forms: { ru: [string, string, string]; en: [string, string] }): string {
  if (current === "en") return n === 1 ? forms.en[0] : forms.en[1];
  const [one, few, many] = forms.ru;
  const d = n % 10, h = n % 100;
  if (h >= 11 && h <= 14) return many;
  if (d === 1) return one;
  if (d >= 2 && d <= 4) return few;
  return many;
}

export function locale(): string {
  return current === "ru" ? "ru-RU" : "en-US";
}
