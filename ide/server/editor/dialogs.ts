import type { Dialogs } from "@vnoc/host/editor.ts";

import { NOT_YET } from "../notYet.ts";

/** No message box yet (S5): what would be said is a line in the log, and no button is ever pressed. The progress line is S5 too, and so are a question, a list and a box to type in. */
export function createDialogs(log: (line: string) => void): Dialogs {
  const notYet = (what: string) => async (): Promise<never> => {
    log(`not in the browser yet: ${what}`);
    throw new Error(NOT_YET);
  };
  return {
    say: async (level, text) => {
      log(`${level}: ${text}`);
      return undefined;
    },
    progress: (_title, run) => run(),
    confirm: notYet("a question"),
    pick: notYet("a list to pick from"),
    input: notYet("a box to type in"),
  };
}
