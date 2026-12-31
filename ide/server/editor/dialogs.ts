import type { Dialogs } from "@vnoc/host/editor.ts";

/** No message box yet (S5): what would be said is a line in the log, and no button is ever pressed. The progress line is S5 too. */
export function createDialogs(log: (line: string) => void): Dialogs {
  return {
    say: async (level, text) => {
      log(`${level}: ${text}`);
      return undefined;
    },
    progress: (_title, run) => run(),
  };
}
