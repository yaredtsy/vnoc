import * as path from "path";
import * as vscode from "vscode";

import type { How, MenuName } from "@vnoc/host/menu.ts";
import type { Core } from "@vnoc/host/core.ts";
import type { SessionStore } from "@vnoc/host/session.ts";
import type { Problem, TreeNode } from "@vnoc/shared/messages";
import { chainAt, findNode, nodeAtPath } from "@vnoc/shared/tree";

// What VS Code hands a command that a menu of the window's table (`host/menu.ts`) also has: a node, a Uri, the Explorer's list, or nothing at all, which means the node at the cursor.
// Each is turned into what a page would have said, with what only VS Code knows beside it (`How`). What a page or Needs Attention said goes through as it is.

const isTreeNode = (arg: unknown): arg is TreeNode => typeof arg === "object" && arg !== null && "kind" in arg && "children" in arg;

/** The commands that are about a node, and take it from a Uri or the cursor when the argument names none. */
const ABOUT_A_NODE: ReadonlySet<MenuName> = new Set<MenuName>([
  "vnoc.revealInSidebar",
  "vnoc.openInCanvas",
  "vnoc.focus",
  "vnoc.showCalls",
  "vnoc.showDocs",
  "vnoc.addDoc",
  "vnoc.attachMissingDocHere",
  "vnoc.writeId",
  "vnoc.goToCode",
  "vnoc.copyPath",
  "vnoc.expandAll",
  "vnoc.expand",
  "vnoc.collapse",
  "vnoc.showCodeInCard",
  "vnoc.hideCodeInCard",
  "vnoc.editInCard",
  "vnoc.showTours",
]);

/** A card's or a row's menu (`nodeContext`), or an ID lost row of Needs Attention. */
const namesANode = (arg: unknown): boolean =>
  typeof arg === "object" && arg !== null && ("nodeKey" in arg || (arg as { row?: unknown }).row === "lostId" || (arg as { role?: unknown }).role === "call");

/** Cursor moves come in bursts; look at where it rests. */
const CURSOR_DEBOUNCE_MS = 200;

/** The editor whose cursor counts: the active one, else a visible code editor (clicking into a webview leaves none active). */
const cursorEditor = () => vscode.window.activeTextEditor ?? vscode.window.visibleTextEditors[0];

export class Arguments {
  constructor(
    private readonly core: Core,
    private readonly store: SessionStore,
  ) {}

  async of(name: MenuName, arg: unknown, selected?: unknown): Promise<{ argument: unknown; how: How }> {
    // the editor's or a tab's menu passes the file's Uri alone; the Explorer passes it with the list of selected ones. From an editor the canvas opens beside it
    const how: How = arg instanceof vscode.Uri && !Array.isArray(selected) ? { beside: true } : {};
    if (isTreeNode(arg)) return { argument: { nodeKey: arg.id }, how: { ...how, node: arg } };
    // only the tree view of Needs Attention names this command here, and it draws the rows itself
    if (name === "vnoc.openProblem") return { argument: arg, how: { problem: (arg as { problem?: Problem } | undefined)?.problem } };
    if (!ABOUT_A_NODE.has(name) || namesANode(arg)) return { argument: arg, how };
    // Show Docs follows the cursor unless something names a node: the Explorer, or a right-click on a tab that is not the active one
    const otherTab = arg instanceof vscode.Uri && vscode.window.activeTextEditor?.document.uri.toString() !== arg.toString();
    if (name === "vnoc.showDocs" && !Array.isArray(selected) && !otherTab) return { argument: undefined, how };
    const node = await this.nodeFor(arg, selected);
    return { argument: { nodeKey: node.id }, how: { ...how, node } };
  }

  /**
   * The node a command is about: a node; a menu's `nodeKey` or an ID lost row; else what VS Code passed, which is the Explorer's Uri with the list of selected Uris after it, the editor menu's
   * Uri alone (the active editor's own document means "the node at the cursor", any other Uri is that file), or nothing, from the palette or a key binding.
   */
  async nodeFor(arg: unknown, selected?: unknown): Promise<TreeNode> {
    if (isTreeNode(arg)) return arg;
    const tree = this.core.tree ?? (await this.core.loadStructure()).root;
    if (namesANode(arg)) {
      const named = arg as { row?: unknown; item?: { key?: unknown }; nodeKey?: unknown };
      const hit = findNode(tree, String(named.row === "lostId" ? named.item?.key : named.nodeKey));
      if (!hit) throw new Error("That node is not in the structure any more.");
      return hit;
    }
    const folder = vscode.workspace.workspaceFolders?.[0];
    if (arg instanceof vscode.Uri && folder && (Array.isArray(selected) || vscode.window.activeTextEditor?.document.uri.toString() !== arg.toString())) {
      const hit = nodeAtPath(tree, path.relative(folder.uri.fsPath, arg.fsPath).split(path.sep).join("/"));
      if (!hit) throw new Error("V-NOC has not read that file or folder (it is not a file V-NOC reads, or it is ignored).");
      return hit;
    }
    const chain = await this.chainAtCursor();
    if (chain.length === 0) throw new Error("Put the cursor in a file V-NOC reads.");
    return chain[chain.length - 1];
  }

  /** The nodes around the cursor: the file, then the class or function it is in (innermost last). */
  async chainAtCursor(): Promise<TreeNode[]> {
    const editor = cursorEditor();
    const folder = vscode.workspace.workspaceFolders?.[0];
    if (!editor || !folder) return [];
    const tree = this.core.tree ?? (await this.core.loadStructure()).root;
    const relative = path.relative(folder.uri.fsPath, editor.document.uri.fsPath).split(path.sep).join("/");
    return chainAt(tree, relative, editor.selection.active.line);
  }

  /** Puts the node the text cursor is in into the session's `cursor`. */
  syncCursor(): void {
    void this.chainAtCursor().then((chain) => this.store.dispatch({ type: "cursor", id: chain[chain.length - 1]?.id ?? null }), () => {});
  }

  /** The session's `cursor` follows the cursor. Only a code editor moves it: clicking into a webview does not clear it. */
  followCursor(): vscode.Disposable {
    let timer: NodeJS.Timeout | undefined;
    const soon = (editor: vscode.TextEditor | undefined) => {
      if (!editor) return;
      clearTimeout(timer);
      timer = setTimeout(() => this.syncCursor(), CURSOR_DEBOUNCE_MS);
    };
    return vscode.Disposable.from(
      vscode.window.onDidChangeTextEditorSelection((e) => soon(e.textEditor)),
      vscode.window.onDidChangeActiveTextEditor(soon),
      { dispose: () => clearTimeout(timer) },
    );
  }
}
