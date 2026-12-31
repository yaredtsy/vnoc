import * as fs from "node:fs/promises";
import * as path from "node:path";

import type { CoreLink } from "@vnoc/host/core.ts";
import type { Editor } from "@vnoc/host/editor.ts";
import { serve } from "@vnoc/host/relay.ts";
import { type VnocWindow, createWindow } from "@vnoc/host/window.ts";

import type { ToServer } from "../wire.ts";
import { createDialogs } from "./editor/dialogs.ts";
import { createFiles } from "./editor/files.ts";
import { BrowserPages } from "./editor/pages.ts";
import { createShow } from "./editor/show.ts";
import type { KeptStore } from "./editor/store.ts";
import { notYet } from "./notYet.ts";
import type { Front } from "./socket.ts";

// One open project: a core and a window of V-NOC over it (docs/38-standalone/03-the-server.md §4). The window is made when the first tab connects and
// stays when the tab goes, so a reload is where it was.

export interface ProjectOptions {
  /** the folder's real path */
  folder: string;
  /** what the window remembers */
  store: KeptStore;
  /** the line to a core, made when the first tab connects */
  link(): CoreLink;
  log(line: string): void;
  /** to the terminal: what a person can act on */
  tell?(line: string): void;
}

export interface Project extends Front {
  stop(): Promise<void>;
}

export function createProject({ folder, store, link, log, tell }: ProjectOptions): Project {
  const pages = new BrowserPages();
  let window: VnocWindow | undefined;

  const open = (): VnocWindow => {
    const editor: Editor = {
      folder,
      store,
      // the project's files, and V-NOC's own folder, which is at the git root: above the folder when a folder inside a repository was opened
      files: createFiles(async () => {
        const gitRoot = window?.core.gitRoot;
        return gitRoot === undefined ? [folder] : [folder, path.join(await fs.realpath(gitRoot), ".vnoc")];
      }),
      dialogs: createDialogs(log),
      show: createShow((message) => pages.tell(message), log),
      pages,
      // the menus' keys are read by the menu, which is S5
      setKey: () => {},
      log,
      treeClick: () => "auto",
      copy: async (text) => pages.tell({ show: "copy", text }),
      // the foot is S5
      tourStatus: () => {},
      // *Trust This Folder* is S4; the card has the core's sentence already
      untrusted: log,
      coreStopped: (reason) => {
        log(reason);
        tell?.(`${folder}: ${reason}`);
      },
    };
    const made = createWindow({ editor, link: link(), actions: notYet(log) });
    made.start();
    return made;
  };

  function receive(vnoc: VnocWindow, message: ToServer): void {
    if ("front" in message) return pages.setFront(message.front);
    if ("closed" in message) {
      pages.closed(message.closed);
      if (message.closed !== "sidebar") vnoc.pageClosed(message.closed);
      return;
    }
    const { page, message: said } = message;
    pages.heard(page);
    if (said.type === "req") {
      const answer = pages.answerTo(page);
      void serve(vnoc.handlers, said).then(answer);
    } else if (said.type === "close") {
      // the shell takes the frame away and says `closed`
      if (page !== "sidebar") pages.tell({ show: "close", page });
    } else {
      if (said.type === "sidebarRendered") pages.sidebarDrew();
      vnoc.note(said);
    }
  }

  return {
    connect(send, frames) {
      pages.connect(send, frames);
      const vnoc = (window ??= open());
      return {
        receive: (message) => receive(vnoc, message),
        gone: () => {
          pages.gone();
          vnoc.sidebarClosed();
        },
      };
    },
    async stop() {
      window?.dispose();
      await window?.stop();
      store.flush();
    },
  };
}
