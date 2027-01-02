import * as vscode from "vscode";

// The STRUCTURE view's loading state (docs/16-ui-redesign/06-sidebar.md §8): while the first read of the code is on its way the view shows VS Code's own thin
// progress line (the page draws the skeleton rows). Later reads, when the index changes under rows already drawn, are quiet. Which read is which is the
// window's (`host/window.ts`); the line is also shown while call trees are fetched.

let starts = 0;

/** Runs `run` with the progress line on the view; it ends when `run` does, whether it worked or not. `firstRead`: it is the first read of the code. */
export function structureLine<T>(run: () => Promise<T>, firstRead: boolean): Promise<T> {
  if (firstRead) starts++;
  return Promise.resolve(vscode.window.withProgress({ location: { viewId: "vnoc.structure" } }, run));
}

/** How many times the line was started for a first read (the test suite reads it). */
export const readingStarts = (): number => starts;
