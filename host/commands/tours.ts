import { type ContextId, MAIN } from "@vnoc/shared/session.ts";
import type { TourId, TourRow, ToursAnswer } from "@vnoc/shared/tours.ts";
import { findNode } from "@vnoc/shared/tree.ts";

import { pickItem } from "../tours.ts";
import type { Pieces } from "./index.ts";

// A tour opened, and the ways from a tour and to the tours of a node.

export function tourCommands({ core, editor, session, openTourDialogs }: Pieces) {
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

  /** The node selected in the window's active context (a tour's: the current stop's), if the tree has it. */
  function selectedKey(): string | null {
    const s = session.get();
    const key = s.contexts[s.active]?.selected ?? null;
    return key !== null && core.tree && findNode(core.tree, key) ? key : null;
  }

  /**
   * **Open Tour…**. With a tour's id (`executeCommand("vnoc.openTour", id)`: the host's ⋯ and the suites) it opens that tour and asks nothing. Otherwise the core's list is shown to pick from, in
   * the core's order: with a node selected, the tours on it first under a line *"on reserve_stock"* (`vnoc/tours { first_on }`; the page sorts nothing), then the others.
   */
  async function openTour(id?: unknown): Promise<void> {
    if (typeof id === "string" && id !== "") {
      const { tours } = await core.request<ToursAnswer>("vnoc/tours");
      const row = tours.find((r) => r.id === id);
      if (!row) throw new Error(`There is no tour with the id ${id}.`);
      return openTourById(row.id, row.title);
    }
    await structureRead();
    const key = selectedKey();
    // a node the core refuses (the project's root is every tour's) is no node here: the plain list
    const plain = () => core.request<ToursAnswer>("vnoc/tours");
    const { tours } = await (key !== null ? core.request<ToursAnswer>("vnoc/tours", { first_on: key }).catch(plain) : plain());
    if (tours.length === 0) {
      void editor.dialogs.say("info", "There are no tours yet. Ask your coding agent for one: “give me a tour of …”.");
      return;
    }
    const on = tours.filter((r) => r.on !== undefined && r.on !== null);
    const rest = tours.filter((r) => !on.includes(r));
    const name = key !== null && core.tree ? (findNode(core.tree, key)?.name ?? key) : "";
    const heading = (label: string): { label: string; heading: true; row?: TourRow } => ({ label, heading: true });
    const line = (row: TourRow): { label: string; description?: string; detail?: string; heading?: boolean; row?: TourRow } => pickItem(row);
    const items = on.length > 0 ? [heading(`on ${name}`), ...on.map(line), ...(rest.length > 0 ? [heading("other tours")] : []), ...rest.map(line)] : tours.map(line);
    const picked = await openTourDialogs.pick(items, { title: "Open Tour", placeholder: "Pick a tour", match: ["description", "detail"] });
    if (picked?.row) await openTourById(picked.row.id, picked.row.title);
  }

  return { openTourById, showToursOf, revealTourRoot, selectedKey, openTour };
}
