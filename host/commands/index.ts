import type { Core } from "../core.ts";
import type { Docs } from "../docs.ts";
import type { Dialogs, Editor } from "../editor.ts";
import type { SessionStore } from "../session.ts";
import { callCommands } from "./calls.ts";
import { codeCommands } from "./code.ts";
import { docCommands } from "./docs.ts";
import { editCommands } from "./edit.ts";
import { missingCommands } from "./missing.ts";
import { nodeCommands } from "./nodes.ts";
import { tourCommands } from "./tours.ts";

// What a command does, with no editor: a page asks for it, or a menu of the side does. A command keeps no state of its own.

/** The pieces of its window a command works on. */
export interface Pieces {
  editor: Editor;
  core: Core;
  session: SessionStore;
  docs: Docs;
  /** a doc was added to a node (`WindowActions.docAdded`) */
  docAdded(): void;
  /** where the list of **Open Tour…** is shown: the editor's dialogs, but for the window suite */
  openTourDialogs: Pick<Dialogs, "pick">;
}

export type Commands = ReturnType<typeof createCommands>;

/** The table: name → function. */
export function createCommands(pieces: Pieces) {
  return { ...nodeCommands(pieces), ...codeCommands(pieces), ...docCommands(pieces), ...editCommands(pieces), ...tourCommands(pieces), ...missingCommands(pieces), ...callCommands(pieces) };
}
