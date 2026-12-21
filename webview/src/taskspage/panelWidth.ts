// How wide the Tasks page's panel is (docs/29-tasks/build/06 DOC1): the panel's left edge drags to resize it, and the width is kept for the window. The width is the page's own: the core knows no pixel. Pure: the page and the tests read these.
//
// The most it may be leaves the List what it needs to keep a task's name at 12 characters (`screens/02` §4): the three columns that stay (number, task, state), each at its least, and the bar that is dragged.

import { COLUMNS } from "./columns.ts";

/** The width the panel has until it is dragged: what it was before DOC1. */
export const PANEL_DEFAULT = 420;

/** The least it may be: its tabs, its head and a column of words still fit. */
export const PANEL_LEAST = 300;

/** The bar between the List and the panel, in px. */
export const SEPARATOR = 6;

/** What the List needs of the page, in px: the columns that cannot be hidden, each at its least (the task column is where a name keeps its 12 characters), and the bar. */
export const listRoom = (): number => COLUMNS.filter((c) => !c.hideable).reduce((sum, c) => sum + c.min, 0) + SEPARATOR;

/** The most the panel may be on a page `page` px wide: the rest is the List's. Never under the least. */
export const panelMost = (page: number): number => Math.max(PANEL_LEAST, page - listRoom());

/** The width the panel is drawn at: the one kept (or the default), held between its least and its most for this page. */
export const panelWidthOf = (kept: number | null, page: number): number => Math.min(panelMost(page), Math.max(PANEL_LEAST, Math.round(kept ?? PANEL_DEFAULT)));

/** A width read from what was kept: a finite number, or none. */
export const readWidth = (raw: unknown): number | null => (typeof raw === "number" && Number.isFinite(raw) && raw >= PANEL_LEAST && raw <= 4000 ? Math.round(raw) : null);
