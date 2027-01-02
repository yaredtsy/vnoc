import * as path from "path";

import type { Range, TreeNode } from "@vnoc/shared/messages";
import type { ContextId } from "@vnoc/shared/session.ts";
import { findNode } from "@vnoc/shared/tree.ts";

import { fileIn } from "./inFolder.ts";
import type { Pieces } from "./index.ts";

// A node clicked, and its code: a row of the tree, Go to Code, a call site.

/** Where to put the cursor to show a node's definition: its first character. */
const startOf = ({ range }: TreeNode): Range | null => (range ? { start: range.start, end: range.start } : null);

export function nodeCommands({ core, editor, session }: Pieces) {
  async function nodeOf(key: string): Promise<TreeNode> {
    const node = findNode(core.tree ?? (await core.loadStructure()).root, key);
    if (!node) throw new Error("That node is not in the structure any more.");
    return node;
  }

  /** The file or folder of a path below the opened folder. */
  const absolute = (relative: string) => (editor.folder ? path.join(editor.folder, relative) : relative);

  /** The definition in an editor (the file, for a file). */
  const showCode = (node: TreeNode, how?: { glance?: boolean; follow?: boolean; keep?: boolean }) => editor.show.code(absolute(node.path), startOf(node), how);

  /**
   * A click on a sidebar row (docs/16-ui-redesign/07-sidebar-rows.md §4): the canvas is where you are working while it is open, so a click shows the node
   * there, in the row's context; the code comes along beside it, never on top of it. With the canvas closed it opens the code as a preview tab, like a click
   * in the Explorer. The page has sent the `select` intent already; it is sent again here for a caller that has not (the palette, a test): it changes nothing twice.
   *
   * `pick`: the click is a pick from the search, and the page has sent nothing. With the canvas to show it, only the request is made: the canvas knows what it draws, and
   * selects and frames the call card it has for the node, keeping the view's focus, or else reveals the node by structure. Without it the node is revealed for the sidebar, as a pick always was.
   */
  async function rowClick(context: ContextId, id: string, pick = false): Promise<void> {
    const node = await nodeOf(id);
    const mode = editor.treeClick();
    const onCanvas = mode === "canvas" || (mode === "auto" && editor.pages.isRunning("canvas"));
    if (pick && onCanvas) session.dispatch({ type: "reveal", id: node.id, canvas: true, pick: true }, context);
    else {
      if (pick) session.dispatch({ type: "reveal", id: node.id, canvas: false }, context);
      session.dispatch({ type: "select", id: node.id }, context);
      if (onCanvas) session.dispatch({ type: "reveal", id: node.id, canvas: true }, context);
    }
    if (onCanvas) {
      editor.pages.open("canvas", { keepFocus: true });
      // code already in view beside the canvas follows the click too (canvas and code side by side)
      if (node.kind !== "folder") await showCode(node, { glance: true, follow: true });
      return;
    }
    if (node.kind !== "folder") await showCode(node, { glance: true });
  }

  /** Go to Code: the definition in the editor, always (a folder is shown where the side shows folders), and the keyboard goes to the code. */
  async function goToCode(node: TreeNode, keep?: boolean): Promise<void> {
    if (node.kind === "folder") return editor.show.folder(absolute(node.path));
    await showCode(node, keep ? { keep } : undefined);
  }

  /** `goToCode` for a node key (a card's button). */
  const goToCodeOf = async (key: string, keep?: boolean) => goToCode(await nodeOf(key), keep);

  const codeTab = async (key: string) => editor.show.tab?.(key);

  /** A file below the opened folder, at a range (a call site). `keepFocus`: the list of call sites is moved through, and keeps the keyboard. */
  async function openAt(relative: string, range: Range, how?: { keepFocus?: boolean }): Promise<void> {
    const file = fileIn(editor.folder, relative);
    if (await editor.files.missing(file)) return void editor.dialogs.say("warn", `${relative} is not there any more.`); // Open in Editor on a draft that is gone
    await editor.show.code(file, range, how);
  }

  return { rowClick, goToCode, goToCodeOf, codeTab, openAt };
}
