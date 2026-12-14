// Which rows of a long list are drawn: only those on screen, and a few beyond (docs/29-tasks/screens/02 §9: a plan of a thousand tasks scrolls like one of ten). Every row is one height, so this is arithmetic.

export const ROW_H = 24;
const OVERSCAN = 6;

/** The first and the last row (end excluded) to draw for a scroll area `height` high, scrolled `top`. */
export function windowOf(count: number, top: number, height: number): { start: number; end: number } {
  if (count <= 0) return { start: 0, end: 0 };
  const start = Math.max(0, Math.floor(top / ROW_H) - OVERSCAN);
  const end = Math.min(count, Math.ceil((top + Math.max(height, ROW_H)) / ROW_H) + OVERSCAN);
  return { start: Math.min(start, count), end };
}

/** The `scrollTop` that brings row `index` into view with the least movement. */
export function scrollTo(index: number, top: number, height: number): number {
  if (index < 0) return top;
  const at = index * ROW_H;
  if (at < top) return at;
  if (at + ROW_H > top + height) return at + ROW_H - height;
  return top;
}
