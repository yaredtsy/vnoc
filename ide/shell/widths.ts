// How wide the sidebar and the docs page are, kept for each project in `localStorage`. The canvas has what is left.

export interface Widths {
  side: number;
  docs: number;
}

export const DEFAULTS: Widths = { side: 300, docs: 420 };
/** below these a pane is not dragged; `shell.css` says the same for a window that became small */
export const LEAST = { side: 140, canvas: 200, docs: 200 };

/** What was kept: each width that is a number, and the default of any other. */
export function readWidths(kept: string | null): Widths {
  let read: Partial<Record<keyof Widths, unknown>> = {};
  try {
    const value: unknown = JSON.parse(kept ?? "{}");
    if (typeof value === "object" && value !== null) read = value;
  } catch {
    // the defaults
  }
  const of = (pane: keyof Widths) => {
    const width = read[pane];
    return typeof width === "number" && Number.isFinite(width) ? Math.max(LEAST[pane], Math.round(width)) : DEFAULTS[pane];
  };
  return { side: of("side"), docs: of("docs") };
}
