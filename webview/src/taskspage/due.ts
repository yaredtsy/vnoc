// A due date as the List draws it (docs/29-tasks/screens/02 §4): `Dec 20` on the task that carries it, *due soon* and *late* in the theme's warning and error colours; under it, a row shows a date only
// when it is late (and says whose it is), and a child due after its parent is dim: *due after Add likes*. The words are the core's (`TaskDue`); here is only the colour and how they join.

import type { TaskDue } from "@vnoc/shared/tasks.ts";

export interface DueLook {
  /** `Dec 20`, `Dec 20 · late`, `Dec 20 · after Add likes (Dec 22)` */
  text: string;
  /** `late` · `soon` · `quiet` */
  tone: "late" | "soon" | "quiet";
  /** the hover: where the date comes from */
  title: string;
}

export function dueLook(due: TaskDue): DueLook {
  const marked = due.mark === null ? due.short : `${due.short} · ${due.mark}`;
  const text = due.after !== null ? `${marked} · after ${due.after.task} (${due.after.short})` : marked;
  const tone = due.mark === "late" ? "late" : due.mark === "due soon" ? "soon" : "quiet";
  const title = due.from !== null ? `due ${due.day}, from ${due.from}` : `due ${due.day}`;
  return { text, tone, title };
}

/** The colour of a tone: variables of the editor's theme. */
export const TONE_COLOR: Record<DueLook["tone"], string | undefined> = {
  late: "var(--vscode-editorError-foreground, #f14c4c)",
  soon: "var(--vscode-editorWarning-foreground, #cca700)",
  quiet: undefined,
};
