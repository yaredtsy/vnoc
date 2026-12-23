// A due date as the List draws it (docs/29-tasks/screens/02 §4): `20 Dec` on the task that carries it, *due soon* and *late* in the theme's warning and error colours; under it, a row shows a date only
// when it is late (and says whose it is), and a child due after its parent is dim: *due after Add likes*. The words are the core's, whole (`TaskDue.text` and `title`); here is only the colour.

import type { TaskDue } from "@vnoc/shared/tasks.ts";

export interface DueLook {
  /** `20 Dec`, `20 Dec · late`, `20 Dec · after Add likes (22 Dec)` */
  text: string;
  /** `late` · `soon` · `quiet` */
  tone: "late" | "soon" | "quiet";
  /** the hover: where the date comes from */
  title: string;
}

export function dueLook(due: TaskDue): DueLook {
  const tone = due.mark === "late" ? "late" : due.mark === "due soon" ? "soon" : "quiet";
  return { text: due.text, tone, title: due.title };
}

/** The colour of a tone: variables of the editor's theme. */
export const TONE_COLOR: Record<DueLook["tone"], string | undefined> = {
  late: "var(--vscode-editorError-foreground, #f14c4c)",
  soon: "var(--vscode-editorWarning-foreground, #cca700)",
  quiet: undefined,
};
