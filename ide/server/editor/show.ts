import * as fs from "node:fs/promises";
import * as path from "node:path";

import type { Dialogs, Show } from "@vnoc/host/editor.ts";
import type { Range } from "@vnoc/shared/messages";

import type { ToShell } from "../../wire.ts";
import type { BrowserPages } from "./pages.ts";

/**
 * Where V-NOC's code and files are shown in the browser: the code editor beside the canvas (docs/38-standalone/04-the-shell.md §5). An address goes to the shell.
 * There is no Explorer for a folder: a message says so. `folder`: the opened one, as a real path. `text`: a file of the project, read.
 */
export function createShow(folder: string, pages: BrowserPages, tell: (message: ToShell) => void, say: Dialogs["say"], text: (file: string) => Promise<string>): Show {
  const inside = (file: string) => (file.startsWith(folder + path.sep) ? path.relative(folder, file).split(path.sep).join("/") : undefined);

  /** The path of a file below the opened folder, as the pages name it; `undefined`, and a message, when it is not below it. */
  async function relative(file: string): Promise<string | undefined> {
    // by its name first, as the tree has it; a path that goes by a link (the git root's, above) is followed
    const found = inside(path.resolve(file)) ?? inside(await fs.realpath(file).catch(() => file));
    if (found === undefined) void say("info", `${file} is not in the opened folder: the browser shows only what is in it.`);
    return found;
  }

  function show(file: string, range: Range | null, keep?: boolean): void {
    pages.toCode("showCode", { path: file, range, ...(keep ? { keep } : {}) });
  }

  const folderWords = (what: string) => void say("info", `${what} is a folder: the browser has no Explorer to show it in.`);

  return {
    url: async (url) => {
      if (/^https?:\/\//i.test(url)) tell({ show: "url", url });
    },
    file: async (file) => {
      if ((await fs.stat(file).catch(() => undefined))?.isDirectory()) return folderWords(file);
      const found = await relative(file);
      if (found === undefined) return;
      pages.openCode();
      show(found, null);
    },
    code: async (file, range, how) => {
      // `glance` and `follow`: a click in the tree, which opens nothing and brings nothing to the front
      const click = how?.glance || how?.follow;
      if (click && !pages.codeOpen) return;
      const found = await relative(file);
      if (found === undefined) return;
      if (!click) pages.openCode(how?.keepFocus);
      show(found, range, how?.keep);
    },
    tab: (key) => {
      pages.openCode();
      pages.toCode("showTab", { key });
    },
    folder: async (named) => folderWords(named),
    // a dialog over the window: both texts go to its page, and nothing is written
    diff: async (left, file) => pages.openDiff({ title: left.title, path: file, left: left.text, right: await text(file) }),
    // the docs page with the new doc chosen; it can be written in from S7 on
    newDoc: async (node, file) => pages.openDocs(node, file),
  };
}
