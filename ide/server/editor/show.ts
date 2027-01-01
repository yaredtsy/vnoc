import type { Dialogs, Pages, Show } from "@vnoc/host/editor.ts";

import type { ToShell } from "../../wire.ts";
import { NO_EDITOR } from "../notYet.ts";

/**
 * An address goes to the shell. Code and files are not shown in the browser yet (the code editor is S6), and there is no Explorer for a folder: a
 * message says so, but for a click in the tree, which selects its node and shows it on the canvas, and needs no more.
 */
export function createShow(tell: (message: ToShell) => void, log: (line: string) => void, say: Dialogs["say"], openDocs: Pages["openDocs"]): Show {
  const notShown = (what: string, words: string) => {
    log(`not in the browser yet: show ${what}`);
    void say("info", words);
  };
  return {
    url: async (url) => {
      if (/^https?:\/\//i.test(url)) tell({ show: "url", url });
      else log(`not opened, it is not an http address: ${url}`);
    },
    file: async (file) => notShown(`the file ${file}`, NO_EDITOR),
    code: async (file, _range, how) => {
      // `glance` and `follow`: a click in the tree
      if (how?.glance || how?.follow) log(`not in the browser yet: show the code of ${file}`);
      else notShown(`the code of ${file}`, NO_EDITOR);
    },
    folder: async (folder) => notShown(`the folder ${folder}`, `${folder} is a folder: the browser has no Explorer to show it in.`),
    // the docs page with the new doc chosen; it can be written in from S7 on
    newDoc: async (node, file) => openDocs(node, file),
  };
}
