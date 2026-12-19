// What the plan puts on the code, as the pages draw it (docs/29-tasks/screens/02 §7, build/05 TK25). The core says everything: which ghost stands where (`vnoc/tasksOnCode`), what a mark counts and says, which nodes a
// task lights (`vnoc/taskNodes`). This only turns those words into the parts a row and a card draw, and reads back what was drawn for the test suite. Pure, so it is tested without a browser.

import type { OnCodeDrawn, TaskGhost, TaskMarkRow, TaskNodeMarks, TaskNodes } from "@vnoc/shared/tasks.ts";

/** What the selected task's lens does to a card: nothing selected (`off`), the card is one of its nodes (`lit`), the node to ring (`ring`), or the rest (`dim`). */
export type Lens = "off" | "lit" | "ring" | "dim";

/** The lens on one card. A task that lights nothing (a leaf of no write, a task the store lost) dims nothing. */
export function lensOf(lit: ReadonlySet<string>, ring: string | null, id: string): Lens {
  if (lit.size === 0) return "off";
  if (!lit.has(id)) return "dim";
  return ring === id ? "ring" : "lit";
}

/** One line of a mark's list, as the card opens it and the row's tooltip says it: `✎ 1.2.2 · waiting — rank by the count of likes` (the leaf's description, or a read's why); a read leads with `·`, a ripple with `↳`. */
export function markLine(row: TaskMarkRow): string {
  const lead = row.how === "ripple" ? "↳" : row.mark;
  return `${lead} ${row.number ?? "?"} · ${row.state}${row.line ? ` — ${row.line}` : ""}`;
}

/** The parts a row or a card draws of a node's marks. `chip` is `▣ 2`; `changes` is `✎ 1.2.2`; `planned` is `+2 planned`; `removed`: the name is struck through. */
export interface MarkParts {
  chip: string | null;
  changes: string | null;
  planned: string | null;
  removed: boolean;
  /** the tooltip: what `▣ n` counts, one line for each task */
  tip: string;
  lines: string[];
}

export function markParts(marks: TaskNodeMarks | undefined): MarkParts | null {
  if (!marks) return null;
  const lines = marks.tasks.map(markLine);
  const chip = marks.count > 0 ? `▣ ${marks.count}` : null;
  const changes = marks.changes.length > 0 ? marks.changes.map((c) => `${c.mark} ${c.number ?? "?"}`).join(" ") : null;
  if (chip === null && changes === null && marks.planned_words === null) return null;
  return { chip, changes, planned: marks.planned_words, removed: marks.removed, tip: lines.length > 0 ? `${marks.count === 1 ? "1 open task" : `${marks.count} open tasks`}\n${lines.join("\n")}` : "", lines };
}

/** The words of a ghost's hover: what it is, who will make it, and what it is for (the description of the leaf that makes it). */
export function ghostTip(ghost: TaskGhost): string {
  return [`${ghost.name} · ${ghost.kind} · ${ghost.words}`, ghost.description ?? "", "not written yet"].filter((l) => l !== "").join("\n");
}

type Placed = { id: string; depth: number };

/** What the STRUCTURE view drew, for the test suite: its ghost rows in the list's order, and the nodes that show a mark. `rows` is the whole list, not only what the virtualizer has in the page. */
export function sidebarNote(rows: readonly Placed[], ghosts: ReadonlyMap<string, TaskGhost>, marks: ReadonlyMap<string, TaskNodeMarks>): OnCodeDrawn {
  return {
    surface: "sidebar",
    ghosts: rows.flatMap((r) => (ghosts.has(r.id) ? [{ id: r.id, depth: r.depth, words: ghosts.get(r.id)!.words }] : [])),
    marks: noteMarks(rows, marks, new Set()),
    lens: null,
  };
}

/** What the canvas drew: its ghost cards, the marks on its cards (with the lines of those opened), and the lens as it dims and rings the cards. */
export function canvasNote(cards: readonly Placed[], ghosts: ReadonlyMap<string, TaskGhost>, marks: ReadonlyMap<string, TaskNodeMarks>, open: ReadonlySet<string>, lit: TaskNodes | null, litIds: ReadonlySet<string>): OnCodeDrawn {
  const lens = lit && lit.task !== null && litIds.size > 0 ? lit : null;
  return {
    surface: "canvas",
    ghosts: cards.flatMap((c) => (ghosts.has(c.id) ? [{ id: c.id, depth: c.depth, words: ghosts.get(c.id)!.words }] : [])),
    marks: noteMarks(cards, marks, open),
    lens: lens
      ? {
          task: lens.task!,
          mode: lens.mode,
          lit: lens.nodes.map((n) => n.id).filter((id) => cards.some((c) => c.id === id)),
          ringed: lens.ring !== null && cards.some((c) => c.id === lens.ring) ? lens.ring : null,
          dimmed: cards.filter((c) => lensOf(litIds, lens.ring, c.id) === "dim").map((c) => c.id),
        }
      : null,
  };
}

function noteMarks(places: readonly Placed[], marks: ReadonlyMap<string, TaskNodeMarks>, open: ReadonlySet<string>): OnCodeDrawn["marks"] {
  return places.flatMap((p) => {
    const m = marks.get(p.id);
    const parts = markParts(m);
    if (!m || !parts) return [];
    return [{ id: p.id, count: m.count, removed: m.removed, changes: m.changes.map((c) => `${c.mark} ${c.number ?? "?"}`), planned: m.planned_words, lines: open.has(p.id) ? parts.lines : [] }];
  });
}
