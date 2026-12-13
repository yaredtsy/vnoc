// Where a row dropped on a row goes (docs/29-tasks/build/01 §6, TK24a): onto the row, under it, or between two rows, beside it. This is the geometry of a drop and nothing about a task: whether
// a row may take a child is the core's flag (`allows.add`), and whether the move is right is the core's answer.

export type Place = "before" | "under" | "after";

/**
 * Where a drop at `y` (0 at the top of the row) on a row `height` high goes: the upper quarter is before it, the lower quarter after it, and the middle is under it where the row takes a child.
 * A row that does not (a leaf) has no middle: the half the drop is in decides.
 */
export function dropPlace(y: number, height: number, takesChild: boolean): Place {
  const at = height <= 0 ? 0.5 : y / height;
  if (!takesChild) return at < 0.5 ? "before" : "after";
  if (at < 0.25) return "before";
  if (at > 0.75) return "after";
  return "under";
}
