// The room a row keeps at its end for its buttons (docs/29-tasks/screens/02 §4, build/05 TK38c): exactly as many buttons as it can show, so that a hover covers nothing of the row's right side and moves nothing.

/** One button of a row's end: 18 px wide. */
export const ACTION_W = 18;

/** What decides the buttons of a row: the core's `allows` (`add`, `moves`) and whether there is a page to focus on a parent. */
export interface ActionSet {
  add: boolean;
  moves: boolean;
  onFocus?: unknown;
}

/** How many buttons a row can show: `⌖` on a parent that has the page to focus, `+` where the core allows a child, `⋯` where it allows a move. A leaf that can only be moved has one; a task with all three, three. */
export function countActions(actions: ActionSet, hasChildren: boolean): number {
  return (actions.onFocus && hasChildren ? 1 : 0) + (actions.add ? 1 : 0) + (actions.moves ? 1 : 0);
}
