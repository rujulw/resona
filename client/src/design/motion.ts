// motion tokens: docs/design-system.md

export const springs = {
  /** press, hover, toggles */
  snappy: { type: "spring", stiffness: 520, damping: 34 },
  /** layout changes, route transitions, shared elements */
  soft: { type: "spring", stiffness: 260, damping: 30 },
} as const;

export const durations = { fast: 0.12, base: 0.16, slow: 0.22 } as const;

const FALLBACK_ACCENT = "#efe6d8";

/** Writes the playing artwork's colour into the accent token; null restores the fallback. */
export function setAccent(color: string | null, root: HTMLElement = document.documentElement): void {
  if (color) root.style.setProperty("--accent-live", color);
  else root.style.removeProperty("--accent-live");
}

export { FALLBACK_ACCENT };
