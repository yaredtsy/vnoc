import type { Show } from "@vnoc/host/editor.ts";

import type { ToShell } from "../../wire.ts";

/** An address goes to the shell. Code, files and folders are not shown in the browser yet (the code editor is S6): a line in the log says what was asked. */
export function createShow(tell: (message: ToShell) => void, log: (line: string) => void): Show {
  const notShown = async (what: string, file: string) => log(`not in the browser yet: show the ${what} ${file}`);
  return {
    url: async (url) => {
      if (/^https?:\/\//i.test(url)) tell({ show: "url", url });
      else log(`not opened, it is not an http address: ${url}`);
    },
    file: (file) => notShown("file", file),
    code: (file) => notShown("code of", file),
    folder: (folder) => notShown("folder", folder),
    newDoc: (_node, file) => notShown("new doc", file),
  };
}
