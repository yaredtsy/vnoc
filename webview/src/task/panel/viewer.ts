// What the documents viewer of the panel needs that is not drawing (docs/29-tasks/build/06 DOC1): which document is shown, and what a drop means. Pure. Which documents there are, their order, which are the task's own, which are pages and what may be
// done to one are the core's (`TaskDocRow`); this only picks among them and passes the core's own numbers back.

import type { TaskDocRow } from "@vnoc/shared/tasks.ts";

/** What a document is called in the viewer's own state: the task it is from (none: this task's own), its kind and where it is. */
export const docKey = (d: TaskDocRow): string => `${d.from?.id ?? "own"}:${d.kind}:${d.at}`;

/** The document the viewer shows: the one chosen, if the core still lists it, else the first (the one that is shown when the panel opens). None when the task has none. */
export function chosenOf(docs: readonly TaskDocRow[], key: string | null): TaskDocRow | null {
  return docs.find((d) => docKey(d) === key) ?? docs[0] ?? null;
}

/** A document the viewer may drag: one of the task's own that the core can act on (it says so: `doc`), and the panel allows editing. */
export const canDrag = (d: TaskDocRow, canEdit: boolean): boolean => canEdit && d.n !== null && d.doc !== null;

/** What a drop of `dragged` on `onto` sends: the place of the row it was dropped on (the core's own number, `n`), as `edit --doc <name> --at <n>`. None when it is not a drop on another of the task's own documents. */
export function dropAt(dragged: TaskDocRow, onto: TaskDocRow): { doc: string; at: number } | null {
  if (dragged.doc === null || dragged.n === null || onto.n === null || dragged.n === onto.n) return null;
  return { doc: dragged.doc, at: onto.n };
}
