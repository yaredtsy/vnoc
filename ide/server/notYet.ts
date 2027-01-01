import type { Dialogs } from "@vnoc/host/editor.ts";
import { MENU_NAMES, type MenuName } from "@vnoc/host/menu.ts";
import type { Handlers } from "@vnoc/host/relay.ts";
import type { WindowActions } from "@vnoc/host/window.ts";

// What a page can ask for and the browser cannot do yet. S6 to S10 empty this list, and then the file goes. What is not there says so: the pages show
// no error of most of these, so a message does.

export const NOT_YET = "This is not in the browser yet.";
export const NO_EDITOR = "The code editor is not in the browser yet.";

/** What a page asks that the window would answer, and that needs what the browser does not have yet; with what is said for each. */
const REQUESTS: Partial<Record<keyof Handlers, string>> = {
  pickCallSite: NO_EDITOR, // S6
  tourImportFile: NOT_YET, // S10
};

/** The entries of the menus that the browser leaves out, beside those that are not in the table at all (docs/38-standalone/06-steps.md, S5). */
const MENU_NOT_YET: ReadonlySet<MenuName> = new Set<MenuName>([
  "vnoc.goToCode", // S6, as the next two
  "vnoc.tourGoToCode",
  "vnoc.goToCallSite",
  "vnoc.editInCard", // S7
  "vnoc.tourExportJson", // S10, as the next
  "vnoc.tourOpenJson",
]);

/** The names of the menus' table that the browser draws, and runs. */
export const MENU: readonly MenuName[] = MENU_NAMES.filter((name) => !MENU_NOT_YET.has(name));

type Say = Dialogs["say"];

const refuse = (log: (line: string) => void, say: Say, name: string, words: string) => async (): Promise<never> => {
  log(`not in the browser yet: ${name}`);
  void say("info", words);
  throw new Error(words);
};

/** The window's handlers, with those of `REQUESTS` saying that they are not there. */
export function withNotYet(handlers: Handlers, log: (line: string) => void, say: Say): Handlers {
  return { ...handlers, ...Object.fromEntries(Object.entries(REQUESTS).map(([name, words]) => [name, refuse(log, say, name, words)])) };
}

/** What the window asks of its side and the browser has not; the project adds what it has. */
export function notYet(log: (line: string) => void, say: Say): Omit<WindowActions, "showLog"> {
  const no = (name: string) => refuse(log, say, name, NOT_YET);
  return {
    docAdded: () => {},
    editStartDoc: no("editStartDoc"),
    editSave: no("editSave"),
    editDiff: no("editDiff"),
    focusAttention: no("focusAttention"),
    reportIssue: no("reportIssue"),
    openChange: no("openChange"),
    command: no("command"),
    // a tour as JSON, and the source control view, are S10
    tourFiles: {
      saveJson: no("tourExportJson"),
      openJson: no("tourOpenJson"),
      pickJson: no("tourImportFile"),
      showRefusals: no("showRefusals"),
      clearRefusals: () => {},
      showChanges: () => {
        log("not in the browser yet: showChanges");
        void say("info", NOT_YET);
      },
    },
    stageTicket: () => 0,
  };
}
