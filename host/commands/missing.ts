import * as path from "path";

import type { Problem } from "@vnoc/shared/messages";

import type { Pieces } from "./index.ts";

// What the rows of NEEDS ATTENTION do.

export function missingCommands({ editor }: Pieces) {
  /** Where a problem's click goes. A folder is shown where the side shows folders, never opened as a document. */
  async function openProblem(problem: Problem): Promise<"revealed" | "opened" | "nowhere"> {
    if (!problem.file) return "nowhere";
    const file = path.normalize(problem.file);
    const kind = await editor.files.kind(file);
    if (kind === undefined) throw new Error(`${problem.file} is not there any more.`);
    if (kind === "folder") {
      await editor.show.folder(file);
      return "revealed";
    }
    const start = { line: problem.line ?? 0, character: 0 };
    await editor.show.code(file, { start, end: start }, { here: true });
    return "opened";
  }

  return { openProblem };
}
