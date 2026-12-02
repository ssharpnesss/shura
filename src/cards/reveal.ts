export const shown = new Set<string>();

export function clipClick(text: string): "reveal" | "copy" {
  if (shown.has(text)) return "copy";
  shown.add(text);
  return "reveal";
}

export function hideAll(): void {
  shown.clear();
}

export function collapse(card: string): boolean {
  if (card !== "clipboard") return false;
  hideAll();
  return true;
}
