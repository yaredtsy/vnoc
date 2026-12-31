import type { WindowActions } from "@vnoc/host/window.ts";

// What a page can ask for and the browser cannot do yet. S5 to S7 empty this list, and then the file goes.

export const NOT_YET = "This is not in the browser yet.";

export function notYet(log: (line: string) => void): WindowActions {
  const no = (name: string) => async (): Promise<never> => {
    log(`not in the browser yet: ${name}`);
    throw new Error(NOT_YET);
  };
  return {
    addDoc: no("addDoc"),
    editStartDoc: no("editStartDoc"),
    editSave: no("editSave"),
    editDiff: no("editDiff"),
    pickCallSite: no("pickCallSite"),
    focusAttention: no("focusAttention"),
    showLog: no("showLog"),
    reportIssue: no("reportIssue"),
    openTour: no("openTour"),
    openChange: no("openChange"),
    command: no("command"),
    tourActions: {
      writeIds: no("tourWriteIds"),
      settings: no("tourSettingsPick"),
      delete: no("tourDelete"),
      undo: no("tourUndo"),
      deleteFinished: no("tourDeleteFinished"),
      share: no("tourShare"),
      importFile: no("tourImportFile"),
      checkAll: no("tourCheckAll"),
      ask: no("tourAsk"),
    },
    stageTicket: () => 0,
  };
}
