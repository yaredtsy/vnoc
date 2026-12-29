// How the tree grows when a card is opened (docs/16-ui-redesign/03-canvas.md §6.2): the cards below glide to their new rows, then each new call's line draws from its caller
// to its card, and the card comes in at the line's end. Closing: the cards below glide back, what was closed just goes. Pure: this decides what enters, what glides and
// when each starts; Canvas.tsx draws it. The layout itself is never delayed: the final places are in the state at once, only the drawing travels.

/** How long the cards below take to glide to their rows. */
export const GLIDE_MS = 220;
/** How long one line takes to draw from its caller to its card. */
export const EDGE_MS = 260;
/** A new card starts this long after its line starts (the line is about two thirds there), and takes CARD_MS to come in. */
export const CARD_AFTER_MS = 170;
export const CARD_MS = 150;
/** New cards start one after another, this far apart, top to bottom... */
export const STEP_MS = 35;
/** ...but the last one starts at most this long after the first, however many there are. */
export const SPREAD_MS = 350;
/** More cards than this in the drawing: no motion at all. */
export const MAX_CARDS_MOVING = 150;
/** A new card moves this many pixels into place, from the side its line comes from. */
export const SLIDE_PX = 8;

/** A card where it is seen: `opacity` and `line` (how much of the line into it is drawn) are 1 unless a motion is still bringing it in. */
export type Spot = { id: string; x: number; y: number; opacity?: number; line?: number };
/** A card of the new layout, in reading order (top to bottom). */
export type Row = Spot & { parentId: string | null };

/** What is remembered between two layouts: the cards that were open, and the ones opened that have not drawn their children yet (their calls are still being read). */
export type Watch = { open: ReadonlySet<string>; waiting: ReadonlySet<string> };

/**
 * Who was opened or closed by this layout. `open`: the open set now (the session's). A card opened whose children are not there yet stays in `waiting`, so that the children, when
 * their calls arrive, are still "because it was opened". Nothing else is a reason: a refresh, an edit, a context or Focus (a new canvas starts with nothing waiting).
 */
export function watchOpen(before: Watch, open: ReadonlySet<string>, rows: readonly Row[], answered: ReadonlySet<string> = none): { watch: Watch; opened: ReadonlySet<string>; closed: boolean } {
  const opened = new Set<string>();
  for (const id of open) if (!before.open.has(id) || before.waiting.has(id)) opened.add(id);
  const closed = [...before.open].some((id) => !open.has(id));
  const parents = new Set(rows.map((r) => r.parentId));
  const waiting = new Set([...opened].filter((id) => !parents.has(id) && !answered.has(id)));
  return { watch: { open, waiting }, opened, closed };
}

export type Entry = { at: number; lineMs: number; card: number; cardMs: number; to: Spot };

export type Growth = {
  /** a card that stays and moves: where it is seen now, and where its row is */
  glide: ReadonlyMap<string, { from: Spot; to: Spot }>;
  /** a new card: when its line starts (`at`, ms after the plan's start) and how long it takes, when the card starts and how long it takes, and its row */
  enter: ReadonlyMap<string, Entry>;
  /** a card still coming in from an earlier plan: it goes on from the opacity and the drawn part of its line it has, over `ms` */
  carry: ReadonlyMap<string, { opacity: number; line: number; ms: number; to: Spot }>;
  /** the whole thing is over after this long */
  total: number;
};

/** How long the eye has the lone card before its calls connect, when they are known already (Focus). */
export const INTRO_PAUSE_MS = 100;

/**
 * When each new card and its line start. The first level (a card whose parent is not new) connects one after another, top to bottom; a card under a new card (a remembered open set
 * that opens at once) has its line and itself fade in with its parent's card. Reading order puts a parent before its children. The last start is at most SPREAD_MS after the first.
 */
function schedule(fresh: readonly Row[], start: number): Map<string, Entry> {
  const ids = new Set(fresh.map((r) => r.id));
  const first = fresh.filter((r) => r.parentId === null || !ids.has(r.parentId));
  const deeper = fresh.length > first.length;
  const step = first.length > 1 ? Math.min(STEP_MS, (SPREAD_MS - (deeper ? CARD_AFTER_MS : 0)) / (first.length - 1)) : 0;
  const out = new Map<string, Entry>();
  let i = 0;
  for (const r of fresh) {
    const to = { id: r.id, x: r.x, y: r.y };
    const parent = r.parentId === null ? undefined : out.get(r.parentId);
    if (parent) out.set(r.id, { at: parent.card, lineMs: CARD_MS, card: parent.card, cardMs: CARD_MS, to });
    else {
      const at = start + i++ * step;
      out.set(r.id, { at, lineMs: EDGE_MS, card: at + CARD_AFTER_MS, cardMs: CARD_MS, to });
    }
  }
  return out;
}

/**
 * Whether a drawing that has just been made is an opening: Focus (or Explore) on a function or a class, the first time this drawing is made in this page, and not the first drawing of the page
 * (a restored window, a reload). The project, a folder or a file in Focus never; a drawing that was drawn before (back to a context, a refresh that makes the canvas again) never.
 */
export function introWanted(input: { kind: string; role: string; seenBefore: boolean; pageHasDrawn: boolean }): boolean {
  return input.pageHasDrawn && !input.seenBefore && input.role === "node" && (input.kind === "function" || input.kind === "class");
}

/** What `watchOpen` starts with. A drawing that is an opening has its root "opened": its calls are its children, now or when they arrive. */
export function initialWatch(open: ReadonlySet<string>, root: string, intro: boolean, rows: readonly Row[]): Watch {
  const all = new Set([...open, root]);
  return { open: all, waiting: intro && !rows.some((r) => r.parentId === root) ? new Set([root]) : none };
}

const none: ReadonlySet<string> = new Set();

/**
 * What moves. `seen`: the cards as the person sees them now (a glide that is still on its way counts where it is); `rows`: the new layout, in reading order; `opened` and `closed`: from
 * `watchOpen`; `held`: the cards being dragged, which never move. Null: nothing moves (the usual case).
 */
export function planGrowth(input: { seen: readonly Spot[]; rows: readonly Row[]; opened: ReadonlySet<string>; closed: boolean; held?: ReadonlySet<string>; reduced: boolean; pause?: number }): Growth | null {
  const { seen, rows, opened, closed, reduced } = input;
  if (reduced || rows.length > MAX_CARDS_MOVING || (opened.size === 0 && !closed)) return null;
  const before = new Map(seen.map((s) => [s.id, s]));
  const parentOf = new Map(rows.map((r) => [r.id, r.parentId]));
  /** a new card is "because it was opened" when a card on the way up from it was */
  const underOpened = (id: string): boolean => {
    for (let p = parentOf.get(id) ?? null, hops = 0; p !== null && hops < rows.length; p = parentOf.get(p) ?? null, hops++) if (opened.has(p)) return true;
    return false;
  };
  const fresh = rows.filter((r) => !before.has(r.id) && underOpened(r.id));
  if (fresh.length === 0 && !closed) return null;
  const glide = new Map<string, { from: Spot; to: Spot }>();
  for (const r of rows) {
    const was = before.get(r.id);
    if (was && !input.held?.has(r.id) && (Math.abs(was.x - r.x) > 0.5 || Math.abs(was.y - r.y) > 0.5)) glide.set(r.id, { from: was, to: { id: r.id, x: r.x, y: r.y } });
  }
  // a card or line that was still entering when this opening came goes on from where it is (it is not "new": it was drawn already)
  const carry = new Map<string, { opacity: number; line: number; ms: number; to: Spot }>();
  for (const r of rows) {
    const was = before.get(r.id);
    const opacity = was?.opacity ?? 1;
    const line = was?.line ?? 1;
    if (was && (opacity < 0.999 || line < 0.999)) carry.set(r.id, { opacity, line, ms: Math.max(CARD_MS * (1 - opacity), EDGE_MS * (1 - line), 1), to: { id: r.id, x: r.x, y: r.y } });
  }
  const start = glide.size > 0 ? GLIDE_MS : (input.pause ?? 0);
  const enter = schedule(fresh, start);
  if (glide.size === 0 && enter.size === 0 && carry.size === 0) return null;
  const ends = [...enter.values()].map((e) => Math.max(e.at + e.lineMs, e.card + e.cardMs));
  return { glide, enter, carry, total: Math.max(GLIDE_MS, ...ends, ...[...carry.values()].map((c) => c.ms)) };
}

const clamp = (t: number): number => Math.min(1, Math.max(0, t));
/** Ease-out: quick at first, settling. */
export const easeOut = (t: number): number => 1 - (1 - clamp(t)) ** 2;

/** Where a card is drawn `ms` after the plan started, and how opaque; null when the plan does not move it. */
export function cardAt(plan: Growth, id: string, ms: number): { x: number; y: number; opacity: number } | null {
  const g = plan.glide.get(id);
  const c = plan.carry.get(id);
  const carried = c ? c.opacity + (1 - c.opacity) * easeOut(ms / c.ms) : 1;
  if (g) {
    const k = easeOut(ms / GLIDE_MS);
    return { x: g.from.x + (g.to.x - g.from.x) * k, y: g.from.y + (g.to.y - g.from.y) * k, opacity: carried };
  }
  const e = plan.enter.get(id);
  if (e) {
    const k = easeOut((ms - e.card) / e.cardMs);
    return { x: e.to.x - SLIDE_PX * (1 - k), y: e.to.y, opacity: k };
  }
  return c ? { x: c.to.x, y: c.to.y, opacity: carried } : null;
}

/** How much of a new card's line is drawn, from its caller towards it (0 to 1); 1 for a line the plan does not draw. */
export function lineAt(plan: Growth, target: string, ms: number): number {
  const e = plan.enter.get(target);
  if (e) return easeOut((ms - e.at) / e.lineMs);
  const c = plan.carry.get(target);
  return c ? c.line + (1 - c.line) * easeOut(ms / c.ms) : 1;
}

/** Whether a running plan still ends where the layout now puts its cards (a layout that came meanwhile for another reason did not move them). */
export function stillBound(plan: Growth, rows: readonly Spot[]): boolean {
  const at = new Map(rows.map((r) => [r.id, r]));
  const ends = [...plan.glide.values()].map((g) => g.to).concat([...plan.enter.values()].map((e) => e.to), [...plan.carry.values()].map((c) => c.to));
  return ends.every((to) => {
    const r = at.get(to.id);
    return r !== undefined && Math.abs(r.x - to.x) < 0.5 && Math.abs(r.y - to.y) < 0.5;
  });
}
