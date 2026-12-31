import { type ContextId, MAIN } from "@vnoc/shared/session.ts";
import type { TourId } from "@vnoc/shared/tours.ts";

import type { Pieces } from "./index.ts";

// A tour opened, and the ways from a tour and to the tours of a node.

export function tourCommands({ core, editor, session }: Pieces) {
  /** The session checks its intents against the structure, and the host reads it only while a page asks: with the canvas closed there is none yet. */
  async function structureRead(): Promise<void> {
    if (!core.tree) await core.loadStructure();
  }

  /** Opens a tour as the window's tour context (one that was open is replaced) and brings the canvas up: Open Tour… and the notification's **Open Tour** do the same. */
  async function openTourById(id: TourId, title: string | undefined): Promise<void> {
    await structureRead();
    session.dispatch({ type: "tourOpen", id, title });
    editor.pages.open("canvas");
  }

  /**
   * `▶ N` and **Show Tours** (design 07 §6): the node is selected in its own context (which becomes the active one: the list follows the active context's selection), the TOURS
   * section is switched to **On the selected node** and shown. A tour context has no selection of this kind: the node is selected in MAIN instead.
   */
  async function showToursOf(key: string, context: ContextId): Promise<void> {
    await structureRead();
    const held = session.get().contexts[context];
    const where = !held || held.kind === "tour" ? MAIN : context;
    session.dispatch({ type: "activate", id: where }, where);
    session.dispatch({ type: "select", id: key }, where);
    session.dispatch({ type: "tourView", view: "onSelection" }, where);
    await editor.pages.openSidebar();
    editor.pages.emit("viewCommand", { name: "showTours" });
  }

  /** **Reveal Root in Main** on a tour's row: MAIN selects the tour's first stop and is the context the canvas draws. The tour stays where it was. A root with no node in the tree has nothing to reveal. */
  async function revealTourRoot(key: string | null): Promise<void> {
    if (key === null) throw new Error("That tour's first stop is not in the structure any more.");
    await structureRead();
    session.dispatch({ type: "reveal", id: key, canvas: true }, MAIN);
    session.dispatch({ type: "activate", id: MAIN }, MAIN);
    editor.pages.open("canvas");
  }

  return { openTourById, showToursOf, revealTourRoot };
}
