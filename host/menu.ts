import { type CallId, isCallId, resolveCall } from "@vnoc/shared/calls.ts";
import type { CallTreeNode, MissingNode, Problem, TreeNode } from "@vnoc/shared/messages";
import { type ContextId, type ContextState, MAIN } from "@vnoc/shared/session.ts";
import type { TourId } from "@vnoc/shared/tours.ts";
import { MISSING_PIN, findNode } from "@vnoc/shared/tree.ts";

import type { Attention } from "./attention.ts";
import type { CallTrees } from "./callTree.ts";
import type { Commands } from "./commands/index.ts";
import type { Core } from "./core.ts";
import type { Editor } from "./editor.ts";
import { saying } from "./saying.ts";
import type { SessionStore } from "./session.ts";
import type { TourActions } from "./tourActions.ts";
import { type Tours, tourContext } from "./tours.ts";

// Every command that a menu of a page, the sidebar's ⋯ or Needs Attention names and that needs nothing only one side has: its name, and what it does. A side registers them (VS Code as its
// commands) and adds its own. The argument is what the page said of the thing that was clicked (`nodeContext`, `paneContext`, `panelContext`, `tourStopContext`, `tourRowContext` in `webview/`)
// or a row of Needs Attention (`attention.ts`). It comes from a page: each entry checks the fields it uses.

export interface MenuPieces {
  core: Core;
  editor: Editor;
  session: SessionStore;
  callTrees: CallTrees;
  tours: Tours;
  tourActions: TourActions;
  commands: Commands;
  attention: Attention;
  openAsk(from: { key?: string; tour?: TourId }): void;
}

/** What only the side can know of a click. A page cannot set it: it is not the argument. */
export interface How {
  /** the side has the node itself (the Explorer, the cursor, an editor's menu): the argument is not asked which */
  node?: TreeNode;
  /** from an editor or a tab: the canvas opens beside it, so the code stays in view */
  beside?: boolean;
  /** the problem of a row that the side drew itself (VS Code's tree view): no page sent it, so it is not looked up */
  problem?: Problem;
}

export type MenuCommand = (argument?: unknown, how?: How) => Promise<unknown>;

/** "Expand All Below" opens at most this many nodes: the open set is in the saved session and travels with every broadcast. */
const EXPAND_ALL_LIMIT = 500;

const NOT_THERE = "That node is not in the structure any more.";
const NOT_MISSING = "That is not a Missing doc.";
const OPENED_FOLDER = "Docs go on a folder inside the opened folder, not on the opened folder itself.";

const field = (of: unknown, name: string): unknown => (typeof of === "object" && of !== null ? (of as Record<string, unknown>)[name] : undefined);

/** The key a menu named its node by: `nodeKey` of a card or a row, or the row of Needs Attention for a node whose ID was lost. */
function keyOf(argument: unknown): unknown {
  return field(argument, "row") === "lostId" ? field(field(argument, "item"), "key") : field(argument, "nodeKey");
}

async function treeOf({ core }: MenuPieces): Promise<TreeNode> {
  return core.tree ?? (await core.loadStructure()).root;
}

async function nodeOf(p: MenuPieces, argument: unknown, how: How): Promise<TreeNode> {
  if (how.node) return how.node;
  const key = keyOf(argument);
  if (key === undefined) throw new Error("That is not a node.");
  const node = typeof key === "string" ? findNode(await treeOf(p), key) : undefined;
  if (!node) throw new Error(NOT_THERE);
  return node;
}

/** The git root: node ids and the core's paths start there. */
async function rootOf({ core }: MenuPieces): Promise<string> {
  return core.gitRoot ?? (await core.loadStructure()).git_root;
}

/** The context a menu entry is about: the one the card, the row or the header is in (`contextId`), else the active one. */
function contextOf({ session }: MenuPieces, argument: unknown): ContextId {
  const id = field(argument, "contextId");
  return typeof id === "string" && id in session.get().contexts ? id : session.get().active;
}

/** The call a call card's menu is about (`callId`): its id, the context it is in, and its node in the call trees the host holds, which has its sites. */
function callOf(p: MenuPieces, argument: unknown): { id: CallId; context: ContextId; node: CallTreeNode | undefined } {
  const id = field(argument, "callId");
  if (typeof id !== "string" || !isCallId(id)) throw new Error("That is not a call.");
  return { id, context: contextOf(p, argument), node: resolveCall(p.callTrees.all(), id) };
}

/** The id of the card a menu entry is about: a call id for a call card (whose `nodeKey` is its callee), else its node's key. */
async function cardOf(p: MenuPieces, argument: unknown, how: How): Promise<string> {
  return field(argument, "role") === "call" ? callOf(p, argument).id : (await nodeOf(p, argument, how)).id;
}

function tourOf(argument: unknown): { id: TourId; title: string | undefined } {
  const id = field(argument, "tour");
  if (typeof id !== "string") throw new Error("Pick a tour first.");
  const title = field(argument, "title");
  return { id, title: typeof title === "string" ? title : undefined };
}

/** The node a stop of a tour is about. A stop whose node is gone has none. */
function stopKeyOf(argument: unknown): string {
  const key = field(argument, "nodeKey");
  if (typeof key !== "string") throw new Error("That stop's code is not in the structure any more.");
  return key;
}

function missingOf(argument: unknown): MissingNode {
  const node = field(argument, "node");
  const text = (name: string) => typeof field(node, name) === "string";
  if (field(argument, "row") !== "missing" || !text("id") || !text("path") || !text("qualname") || typeof field(node, "docs") !== "number" || !(text("kind") || field(node, "kind") === null)) throw new Error(NOT_MISSING);
  return node as MissingNode;
}

async function nodeForDocs(p: MenuPieces, argument: unknown, how: How): Promise<TreeNode> {
  const node = await nodeOf(p, argument, how);
  if (node.id === "/") throw new Error(OPENED_FOLDER);
  return node;
}

function expandAll({ session, editor }: MenuPieces, node: TreeNode): void {
  const ids: string[] = [];
  const walk = (n: TreeNode) => {
    if (n.children.length === 0 || ids.length >= EXPAND_ALL_LIMIT) return;
    ids.push(n.id);
    n.children.forEach(walk);
  };
  walk(node);
  session.dispatch({ type: "expand", ids });
  if (ids.length >= EXPAND_ALL_LIMIT) void editor.dialogs.say("info", `V-NOC opened the first ${EXPAND_ALL_LIMIT} nodes below ${node.name}. Open the rest where you need them.`);
}

/** Open Canvas, on a node: the canvas comes up with the node revealed and selected, keeping the focus unless it hides the node. */
function openCanvasAt({ session, editor }: MenuPieces, id: string, beside = false): void {
  session.dispatch({ type: "reveal", id, canvas: true });
  editor.pages.open("canvas", { beside });
}

/**
 * Show Calls (docs/16-ui-redesign/05-calls-as-nodes.md §7): Open in Canvas on the function (beside the editor when run from one), then open it. The host sees it is open and fetches its
 * calls. The answer decides what to say: a failure, or a class that calls nothing when it is created.
 */
function showCalls(p: MenuPieces, node: TreeNode, beside = false): void {
  if (node.kind !== "function" && node.kind !== "class") throw new Error("Calls start at a function or a class.");
  // R7: a class's own calls are under its `__init__`. A class with one of its own shows those; one without (it may inherit one) is its own entry
  const init = node.kind === "class" ? node.children.find((c) => c.name === "__init__") : undefined;
  if (init) return showCalls(p, init, beside);
  openCanvasAt(p, node.id, beside);
  p.session.dispatch({ type: "expand", ids: [node.id] });
  void p.callTrees.settled(node.id).then((answer) => {
    // a folder that is not trusted was said once already, with the button that trusts it (`Editor.untrusted`)
    if (answer.state === "failed") return answer.untrusted ? undefined : void p.editor.dialogs.say("error", `V-NOC could not read what ${node.name} calls: ${answer.message}`);
    if (answer.result.root.children.length > 0) return;
    void p.editor.dialogs.say("info", node.kind === "class" ? `${node.name} calls nothing when it is created; open a method to see its calls.` : `${node.name} calls nothing.`);
  });
}

/** Close (08 §5): an EXPLORE context goes with its children; MAIN stays. */
function closeContext({ session }: MenuPieces, id: ContextId): void {
  if (session.get().contexts[id]?.kind === "explore") session.dispatch({ type: "closeContext", id }, id);
}

/** Close Others: every EXPLORE context but this one and the ones it hangs from (closing one of those would close this one with it). */
function closeOtherContexts(p: MenuPieces, keep: ContextId): void {
  const s = p.session.get();
  const keepers = new Set<ContextId>();
  for (let c: ContextState | undefined = s.contexts[keep]; c; c = c.parent === null ? undefined : s.contexts[c.parent]) keepers.add(c.id);
  for (const id of s.order) {
    if (keepers.has(id) || !p.session.get().contexts[id]) continue; // an earlier close may have taken it with it
    closeContext(p, id);
  }
}

type Entry = (p: MenuPieces, argument: unknown, how: How) => unknown;

/** A menu entry that changes only what the canvas draws, on one card. */
const inCard = (name: "showCode" | "hideCode" | "edit"): Entry => async (p, argument, how) => p.editor.pages.emit("viewCommand", { name, key: await cardOf(p, argument, how) });

const ENTRIES = {
  // ── a node's card or row ──
  "vnoc.focus": async (p, argument, how) => {
    p.session.dispatch({ type: "focus", id: (await nodeOf(p, argument, how)).id });
    await p.editor.pages.showSidebar(); // the canvas is not opened
  },
  "vnoc.focusBack": (p) => p.session.dispatch({ type: "focusBack" }),
  "vnoc.openInCanvas": async (p, argument, how) => openCanvasAt(p, (await nodeOf(p, argument, how)).id, how.beside),
  "vnoc.revealInSidebar": async (p, argument, how) => {
    p.session.dispatch({ type: "reveal", id: (await nodeOf(p, argument, how)).id, canvas: false }); // steps the focus back if it hides the node, selects it
    await p.editor.pages.openSidebar();
  },
  // a card's own id: a structure key, or a call id for a call card
  "vnoc.expand": async (p, argument, how) => p.session.dispatch({ type: "expand", ids: [await cardOf(p, argument, how)] }, contextOf(p, argument)),
  "vnoc.collapse": async (p, argument, how) => p.session.dispatch({ type: "toggle", id: await cardOf(p, argument, how) }, contextOf(p, argument)),
  "vnoc.expandAll": async (p, argument, how) => expandAll(p, await nodeOf(p, argument, how)),
  "vnoc.showCalls": async (p, argument, how) => showCalls(p, await nodeOf(p, argument, how), how.beside),
  "vnoc.goToCode": async (p, argument, how) => p.commands.goToCode(await nodeOf(p, argument, how)),
  "vnoc.showCodeInCard": inCard("showCode"),
  "vnoc.hideCodeInCard": inCard("hideCode"),
  // the page shows the card's code if it is not shown, then asks `editStart`: the draft lives in the page (docs/17 E6)
  "vnoc.editInCard": inCard("edit"),
  // with no node the docs page follows the cursor, where the side has one
  "vnoc.showDocs": async (p, argument, how) => (argument === undefined && !how.node ? p.editor.pages.open("docs") : p.editor.pages.openDocs((await nodeOf(p, argument, how)).id)),
  "vnoc.addDoc": async (p, argument, how) => void (await p.commands.addDocTo((await nodeForDocs(p, argument, how)).id)),
  "vnoc.attachMissingDocHere": async (p, argument, how) => {
    const node = await nodeForDocs(p, argument, how);
    return p.commands.attachMissingHere(await rootOf(p), node);
  },
  "vnoc.writeId": async (p, argument, how) => {
    const node = await nodeOf(p, argument, how);
    if (node.node_id === null) throw new Error(`${node.name} has no docs, so there is no ID to write.`);
    if (node.link === "marker") throw new Error(`The ID of ${node.name} is already in the code.`);
    return p.commands.writeId(await rootOf(p), node);
  },
  "vnoc.copyPath": async (p, argument, how) => {
    const node = await nodeOf(p, argument, how);
    await p.editor.copy(node.range ? `${node.path}:${node.range.start.line + 1}` : node.path);
  },
  // the same as a click on a node's `▶ N`
  "vnoc.showTours": async (p, argument, how) => p.commands.showToursOf((await nodeOf(p, argument, how)).id, contextOf(p, argument)),
  // the node it was chosen on, else the selected one, else none
  "vnoc.tourAsk": async (p, argument, how) => p.openAsk({ key: how.node || field(argument, "nodeKey") !== undefined ? (await nodeOf(p, argument, how)).id : (p.commands.selectedKey() ?? undefined) }),

  // ── a call card ──
  "vnoc.explore": (p, argument) => {
    const call = callOf(p, argument);
    p.session.dispatch({ type: "explore", call: call.id, activate: true }, call.context);
  },
  "vnoc.goToCallSite": (p, argument) => p.commands.goToCallSite(callOf(p, argument).node),

  // ── the empty part of a surface, a panel's header, the sidebar's ⋯ ──
  "vnoc.fitView": (p) => p.editor.pages.emit("viewCommand", { name: "fitView" }),
  "vnoc.collapseAll": (p) => p.session.dispatch({ type: "collapseAll" }),
  "vnoc.focusClear": (p) => p.session.dispatch({ type: "focusJump", depth: 0 }),
  "vnoc.clearSelection": (p) => p.session.dispatch({ type: "select", id: null }),
  "vnoc.closeContext": (p, argument) => closeContext(p, contextOf(p, argument)),
  "vnoc.closeOtherContexts": (p, argument) => closeOtherContexts(p, contextOf(p, argument)),
  "vnoc.refreshStructure": (p) => p.core.notify("vnoc/rebuild"), // the way out if the tree ever does not follow the code
  // Search is the sidebar's box: the view comes up and the cursor goes into it. A string argument is the text to start with; anything else is not
  "vnoc.search": async (p, argument) => {
    await p.editor.pages.openSidebar();
    p.editor.pages.emit("viewCommand", { name: "focusSearch", text: typeof argument === "string" ? argument : undefined });
  },
  "vnoc.restoreRemoved": (p) => p.commands.restoreRemoved(),
  "vnoc.removeAllMissing": (p) => p.commands.removeAllMissing(),

  // ── Needs Attention (nothing here changes the session but a click on a node) ──
  "vnoc.open": async (p, argument, how) => p.commands.rowClick(MAIN, (await nodeOf(p, argument, how)).id),
  "vnoc.openMissingDocs": (p, argument) => p.editor.pages.openDocs(MISSING_PIN + missingOf(argument).id),
  "vnoc.relink": async (p, argument) => {
    const node = missingOf(argument);
    const tree = await treeOf(p);
    return p.commands.relinkMissing(await rootOf(p), node, tree);
  },
  "vnoc.removeMissing": (p, argument) => p.commands.removeMissing(missingOf(argument)),
  "vnoc.openNotRead": (p, argument) => {
    const item = field(argument, "item");
    const path = field(item, "path");
    const kind = field(item, "kind");
    if (field(argument, "row") !== "notRead" || (kind !== "truncated" && !(kind === "file" && typeof path === "string"))) throw new Error("That is not something V-NOC did not read.");
    // only a file has something to open
    if (kind === "file") return p.commands.openAt(path as string, { start: { line: 0, character: 0 }, end: { line: 0, character: 0 } });
  },
  "vnoc.openProblem": (p, argument, how) => {
    // a problem names a file anywhere on the disk: of what a page sent, only one the host holds is opened
    const asked = field(argument, "problem");
    const held = how.problem ?? (field(argument, "row") === "problem" && asked ? p.attention.problem(asked as Problem) : undefined);
    if (!held) throw new Error("That problem is not in the list any more.");
    return p.commands.openProblem(held);
  },

  // ── a stop of a tour ──
  // the real file, and MAIN on that node: the tour stays where it was
  "vnoc.tourGoToCode": (p, argument) => p.commands.goToCodeOf(stopKeyOf(argument)),
  "vnoc.tourRevealInMain": (p, argument) => {
    p.session.dispatch({ type: "reveal", id: stopKeyOf(argument), canvas: true }, MAIN);
    p.session.dispatch({ type: "activate", id: MAIN }, MAIN);
  },
  // the docs are this stop's, not the current one's, so the node is selected in the tour's context first
  "vnoc.tourShowDocs": (p, argument) => {
    const key = field(argument, "nodeKey");
    const context = tourContext(p.session.get());
    if (typeof key === "string" && context) {
      p.session.dispatch({ type: "select", id: key }, context.id);
      p.session.dispatch({ type: "activate", id: context.id }, context.id);
    }
    p.editor.pages.open("canvas");
    p.editor.pages.emit("viewCommand", { name: "showDocPanel" });
  },

  // ── a tour's row ──
  "vnoc.tourOpen": (p, argument) => {
    const tour = tourOf(argument);
    return p.commands.openTourById(tour.id, tour.title);
  },
  "vnoc.tourStartAgain": async (p, argument) => {
    const tour = tourOf(argument);
    await p.tours.go(tour.id, "cover");
    await p.commands.openTourById(tour.id, tour.title);
  },
  "vnoc.tourRevealRoot": async (p, argument) => {
    const view = await p.tours.get(tourOf(argument).id);
    await p.commands.revealTourRoot("stops" in view ? (view.stops[0]?.key ?? null) : null);
  },
  "vnoc.tourPin": (p, argument) => p.tourActions.pin(tourOf(argument).id),
  "vnoc.tourCommitAndPin": (p, argument) => p.tourActions.commitAndPin(tourOf(argument).id),
  "vnoc.tourWriteIds": (p, argument) => p.tourActions.writeIds(tourOf(argument).id),
  "vnoc.tourRename": (p, argument) => p.tourActions.rename(tourOf(argument).id),
  "vnoc.tourShare": (p, argument) => p.tourActions.share(tourOf(argument).id, true),
  "vnoc.tourMakePrivate": (p, argument) => p.tourActions.share(tourOf(argument).id, false),
  "vnoc.tourExportJson": (p, argument) => p.tourActions.exportJson(tourOf(argument).id),
  "vnoc.tourOpenJson": (p, argument) => p.tourActions.openJson(tourOf(argument).id),
  "vnoc.tourCopyId": (p, argument) => p.tourActions.copyId(tourOf(argument).id),
  "vnoc.tourAskAgain": (p, argument) => p.openAsk({ tour: tourOf(argument).id }),
  "vnoc.tourDelete": (p, argument) => p.tourActions.delete(tourOf(argument).id),
} satisfies Record<string, Entry>;

export type MenuName = keyof typeof ENTRIES;

export const MENU_NAMES = Object.keys(ENTRIES) as MenuName[];

/** The table, for one window. What goes wrong in an entry is said (`saying.ts`), and it resolves to undefined. */
export function createMenu(p: MenuPieces): Record<MenuName, MenuCommand> {
  const command = (run: Entry): MenuCommand => saying(p.editor.dialogs, async (argument?: unknown, how: How = {}) => await run(p, argument, how));
  return Object.fromEntries(MENU_NAMES.map((name) => [name, command(ENTRIES[name])])) as Record<MenuName, MenuCommand>;
}
