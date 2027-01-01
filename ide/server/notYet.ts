import type { Handlers } from "@vnoc/host/relay.ts";
import type { WindowActions } from "@vnoc/host/window.ts";

// What a page can ask for and the browser cannot do yet. S5 to S7 empty this list, and then the file goes.

export const NOT_YET = "This is not in the browser yet.";

/** What a page asks that the window would answer, and that needs what the browser does not have yet. */
const REQUESTS: (keyof Handlers)[] = [
  "addDoc",
  "openTour",
  "pickCallSite",
  "tourWriteIds",
  "tourSettingsPick",
  "tourDelete",
  "tourUndo",
  "tourDeleteFinished",
  "tourShare",
  "tourImportFile",
  "tourCheckAll",
  "tourAsk",
];

const refuse = (log: (line: string) => void, name: string) => async (): Promise<never> => {
  log(`not in the browser yet: ${name}`);
  throw new Error(NOT_YET);
};

/** The window's handlers, with those of `REQUESTS` saying that they are not there. */
export function withNotYet(handlers: Handlers, log: (line: string) => void): Handlers {
  return { ...handlers, ...Object.fromEntries(REQUESTS.map((name) => [name, refuse(log, name)])) };
}

export function notYet(log: (line: string) => void): WindowActions {
  const no = (name: string) => refuse(log, name);
  return {
    docAdded: () => {},
    editStartDoc: no("editStartDoc"),
    editSave: no("editSave"),
    editDiff: no("editDiff"),
    focusAttention: no("focusAttention"),
    showLog: no("showLog"),
    reportIssue: no("reportIssue"),
    openChange: no("openChange"),
    command: no("command"),
    tourFiles: {
      saveJson: no("tourExportJson"),
      openJson: no("tourOpenJson"),
      pickJson: no("tourImportFile"),
      showRefusals: no("showRefusals"),
      clearRefusals: () => {},
      showChanges: () => log("not in the browser yet: showChanges"),
    },
    stageTicket: () => 0,
  };
}
