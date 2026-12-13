// How a row of the TASKS tree looks: a colour for each state. The state word is the core's (`TaskRow.state`); which colour it gets is a look, and the one place that says so.

const WARNING = "var(--vscode-editorWarning-foreground, #cca700)";

/** The colour of a row's mark, by the state word the core gave; the quiet states have none (the foreground, dim). */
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

/** The class of the word on the right of a row: who has it reads as text, the rest is quiet. */
export function rightClass(kind: string): string {
  return kind === "held" ? "text-foreground" : "text-muted-foreground";
}
