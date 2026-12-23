// How a task is coloured: one colour for each state, from the editor's theme (docs/29-tasks/screens/02 §4): doing blue, *needs you* and review amber, done green, the rest dim. The state word is the
// core's (`TaskRow.state`); which colour it gets is a look, and this is the one place that says so. Every colour is a variable of the editor's theme.

const WARNING = "var(--vscode-editorWarning-foreground, #cca700)";

/** The colour of a state's mark; the quiet states have none and are drawn dim (`text-muted-foreground`). */
export function markColor(state: string): string | undefined {
  switch (state) {
    case "done":
      return "var(--vscode-testing-iconPassed, #73c991)";
    case "doing":
      return "var(--ring)";
    case "review":
    case "needs you":
      return WARNING;
    default:
      return undefined;
  }
}

/** The class of the word on the right of a row: a check that failed reads as an error, who has it as text, the rest is quiet. */
export function rightClass(kind: string): string {
  if (kind === "check") return "text-destructive";
  return kind === "held" ? "text-foreground" : "text-muted-foreground";
}

/** *quiet for 40 min*, on the task held and its started leaf: the theme's warning colour. The words are the core's. */
export const QUIET_COLOR = "var(--vscode-editorWarning-foreground, #cca700)";
