// Calls as nodes (docs/16-ui-redesign/05-calls-as-nodes.md §1): the id of a call node, how to find it again in a call tree, and the small helpers
// both the page and the host use to read a call tree. Pure: no `vscode`, no React, tested with `node --test`.

import type { CallMark, CallSite, CallTreeNode, CallTreeResult, Range, TreeNode } from "./messages";
import { openOf } from "./open.ts";
import type { Session } from "./session.ts";
import { findNode } from "./tree.ts";

/** `call:` + the JSON of `[owner, step, step, …]`: the path of keys from the function that owns the tree to this node. */
export type CallId = string;

const PREFIX = "call:";

/** `call:["app/api.py::checkout","app/order.py::checkout_order","app/inventory.py::reserve_stock"]`. JSON, because a key may hold any character a path can. */
export function callId(owner: string, steps: readonly string[]): CallId {
  return PREFIX + JSON.stringify([owner, ...steps]);
}

export const isCallId = (id: string): id is CallId => id.startsWith(PREFIX);

/** The owner and the steps of a call id; null for anything that is not one. */
export function parseCallId(id: string): { owner: string; steps: string[] } | null {
  if (!isCallId(id)) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(id.slice(PREFIX.length));
  } catch {
    return null;
  }
  if (!Array.isArray(parsed) || parsed.length < 1 || !parsed.every((x) => typeof x === "string")) return null;
  const [owner, ...steps] = parsed as string[];
  return { owner, steps };
}

/**
 * One step of a call id: the callee's key; for a callee the index does not know, `?` + its path + `::` + its qualname. A second sibling with the
 * same step gets `#2`, a third `#3`: two calls to one callee are one node in a merged tree, but twins can still come (an unknown callee in two files).
 * Keys, not child indexes: a call written above an old one moves every index, and with them what is open and selected; keys stay.
 */
export function stepOf(node: CallTreeNode, siblings: readonly CallTreeNode[]): string {
  const base = (n: CallTreeNode) => n.key ?? `?${n.path ?? ""}::${n.qualname}`;
  const mine = base(node);
  let before = 0;
  for (const sibling of siblings) {
    if (sibling === node) break;
    if (base(sibling) === mine) before++;
  }
  return before === 0 ? mine : `${mine}#${before + 1}`;
}

/** Every node under the owner's entry with its id, parents before children. The entry itself is the owner, not a call node. */
export function callNodesIn(owner: string, root: CallTreeNode): { id: CallId; node: CallTreeNode }[] {
  const out: { id: CallId; node: CallTreeNode }[] = [];
  const walk = (parent: CallTreeNode, steps: string[]) => {
    for (const node of parent.children) {
      const way = [...steps, stepOf(node, parent.children)];
      out.push({ id: callId(owner, way), node });
      walk(node, way);
    }
  };
  walk(root, []);
  return out;
}

/** The call node an id names, in the trees we hold (by owner key); undefined when the owner's tree is not here or the path is not in it. */
export function resolveCall(trees: Readonly<Record<string, Pick<CallTreeResult, "root">>>, id: CallId): CallTreeNode | undefined {
  const parsed = parseCallId(id);
  const tree = parsed && trees[parsed.owner];
  if (!parsed || !tree) return undefined;
  let node: CallTreeNode = tree.root;
  for (const step of parsed.steps) {
    const next = node.children.find((child) => stepOf(child, node.children) === step);
    if (!next) return undefined;
    node = next;
  }
  return parsed.steps.length === 0 ? undefined : node;
}

/**
 * What the session needs to know about a call: the callee (`key` null when the project does not know it).
 * `undefined`: the owner's tree is not held, so nothing is known (not loaded yet, failed, dropped): "unknown" is not "gone".
 * `null`: the owner's tree is held and the call is not in it: gone.
 */
export type CallLookup = (call: CallId) => { key: string | null; name: string } | null | undefined;

/** The lookup over the trees held. */
export const callLookup =
  (trees: Readonly<Record<string, Pick<CallTreeResult, "root">>>): CallLookup =>
  (id) => {
    const parsed = parseCallId(id);
    if (!parsed || !trees[parsed.owner]) return undefined;
    const node = resolveCall(trees, id);
    return node ? { key: node.key, name: node.name } : null;
  };

/**
 * Whether the keys inside a call id still exist in the structure (no call tree needed): the owner and every step that names a node. A callee the
 * index does not know (`?…`) cannot be checked and counts as there. False for anything that is not a call id.
 */
export function callExists(tree: TreeNode, id: string): boolean {
  const parsed = parseCallId(id);
  if (!parsed) return false;
  const known = (key: string) => findNode(tree, key) !== undefined;
  return known(parsed.owner) && parsed.steps.every((step) => step.startsWith("?") || known(step) || (/#\d+$/.test(step) && known(step.replace(/#\d+$/, ""))));
}

// ── moved here from webview/src/canvas/calls.ts: both sides read call trees ─────────────────────────────────────────

const MARKS: Record<CallMark, { text: string; title: string }> = {
  recursive: { text: "↻ recursive", title: "It is already above on this path: shown, not entered" },
  cut: { text: "… calls not loaded", title: "The analysis stopped here. Open to load what this function calls." },
  incomplete: { text: "… incomplete", title: "The analysis gave up on part of this" },
  likely: { text: "≈ likely", title: "The engine's best guess for the function called here, not a certainty" },
};

export const markBadge = (mark: CallMark) => MARKS[mark];

/** The mark a call card shows in place of the callee's file name, when it has several: the one that changes what you can do first (05 §6). */
export const MARK_ORDER: readonly CallMark[] = ["recursive", "cut", "incomplete", "likely"];

/** "line 12": a call site as the menu names it (0-based in the message, 1-based for people). */
export const siteLabel = (site: Range): string => `line ${site.start.line + 1}`;

/** "line 16", "lines 16, 31": the 1-based lines of a call's sites, each once, in order. */
export const linesText = (lines: readonly number[]): string => {
  const unique = [...new Set(lines)];
  return `${unique.length === 1 ? "line" : "lines"} ${unique.join(", ")}`;
};

/** Who calls a call node and where: the callee, the caller's name, and the lines (1-based) of the sites. */
export interface CallFacts {
  callee: { key: string | null; name: string };
  callerName: string;
  lines: number[];
}

/**
 * What a call id says about itself, from the trees held: null when its owner's tree is not here or the call is not in it (unknown, or gone).
 * The caller of a first step is the owner; of a later step, the step before it.
 */
export function callFacts(trees: Readonly<Record<string, Pick<CallTreeResult, "root">>>, id: CallId): CallFacts | null {
  const parsed = parseCallId(id);
  const node = resolveCall(trees, id);
  if (!parsed || !node) return null;
  const caller = parsed.steps.length === 1 ? trees[parsed.owner].root : resolveCall(trees, callId(parsed.owner, parsed.steps.slice(0, -1)));
  if (!caller) return null;
  return { callee: { key: node.key, name: node.name }, callerName: caller.name, lines: node.call_sites.map((site) => site.start.line + 1) };
}

/** A site the card can open: it names a file. */
export type OpenableSite = CallSite & { path: string };

/** The sites of a node that can be opened. One with no file (the driver gave none and the parent is outside the folder) has nowhere to go. */
export const listedSites = (node: CallTreeNode): OpenableSite[] => node.call_sites.filter((site): site is OpenableSite => site.path !== null);

/** A site as the list names it: `line 12` in the parent's file, `base.py:12` in another one, so a jump to another file is not a surprise. */
export const siteText = (site: OpenableSite, parentPath: string | null): string =>
  site.path === parentPath ? siteLabel(site) : `${site.path.slice(site.path.lastIndexOf("/") + 1)}:${site.start.line + 1}`;

/** The code changed since this tree was made: the index is on a newer revision than the one its keys were mapped against. */
export const isStale = (tree: CallTreeResult, indexRevision: number): boolean => tree.revision < indexRevision;

/**
 * `isStale` against a structure, and never across a core restart: a restarted core counts revisions from the start again, so a revision from before
 * and one from after say nothing about which is newer. Different runs of the core are not stale; the host drops the old trees, and the page
 * learns it from `callTreesReset`.
 */
export const isStaleIn = (tree: CallTreeResult, structure: { revision: number; epoch?: number }): boolean =>
  (tree.epoch === undefined || structure.epoch === undefined || tree.epoch === structure.epoch) && isStale(tree, structure.revision);

// ── what is under a function or a call node (05 §4) ─────────────────────────────────────────────────────────────────

/** What the host holds about call trees: the trees, and what it is doing about each entry. */
export interface TreeStore {
  trees: Readonly<Record<string, Pick<CallTreeResult, "root" | "warnings">>>;
  /** how many call cards opening each function would show, from the host's probes (05 §3.1) */
  probes?: Readonly<Record<string, { count: number }>>;
  states?: Readonly<Record<string, { state: "loading" | "failed" | "idle"; message?: string }>>;
}

export type Calls =
  | { state: "unknown" } // nothing is known yet (no tree, no probe answer): the chevron's slot is empty, so nothing shifts when it appears
  | { state: "probed"; count: number } // a probe says opening would show `count` cards: a chevron when above 0, `+count` in the footer
  | { state: "loading" }
  | { state: "failed"; message: string }
  | { state: "known"; children: CallTreeNode[]; warnings?: string[] }; // `warnings`: of the tree these are the root's calls of

/** The def keys on the path from the owner of a call id down to the node it names, owner first (a callee the project does not know has no key and is left out). */
function pathOf(trees: TreeStore["trees"], id: CallId): string[] {
  const parsed = parseCallId(id);
  if (!parsed) return [];
  const keys = [parsed.owner];
  let node: CallTreeNode | undefined = trees[parsed.owner]?.root;
  for (const step of parsed.steps) {
    node = node?.children.find((child) => stepOf(child, node!.children) === step);
    if (node?.key) keys.push(node.key);
  }
  return keys;
}

/**
 * The renderer's rule (analyzer 07 §3, docs/30 §4.9): a call whose def is already on the path from the drawn root is shown, not entered. The analyzer applies it inside
 * one tree; when the canvas grafts the callee's own tree under a cut node, that tree was made without the path above, so the canvas applies it here. A match is
 * returned as a copy marked `recursive` with no children (its site and marks kept); the others, and the array itself when there is no match, are returned as they are.
 */
function notEntering(children: CallTreeNode[], path: ReadonlySet<string>): CallTreeNode[] {
  if (!children.some((c) => c.key !== null && path.has(c.key))) return children;
  return children.map((c) => (c.key !== null && path.has(c.key) ? { ...c, marks: c.marks.includes("recursive") ? c.marks : [...c.marks, "recursive" as const], children: [] } : c));
}

/**
 * The calls under a structure function (its key) or a call node (its id), as the canvas draws them one level at a time.
 * A call node that is `cut` (the walk stopped there) and has no children shows the root children of its callee's own tree instead; a def of those that is already on the
 * path from the drawn root is `recursive` (`notEntering`). The path is what the id says (its owner, then the node of each step); an id cannot say what is above its owner,
 * which is what a cut node's callee tree is, so a caller that knows the whole drawn path gives it as `drawn` (the defs from the drawn root down to this node, itself included:
 * the canvas does), and the rule then also holds at every depth of what was grafted. Nodes that are not under a graft are as the analyzer made them.
 */
export function callsOf(store: TreeStore, id: string, drawn?: readonly string[]): Calls {
  const own = (key: string): Calls => {
    const tree = store.trees[key];
    if (tree) return { state: "known", children: tree.root.children, ...(tree.warnings?.length ? { warnings: tree.warnings } : {}) };
    const state = store.states?.[key];
    if (state?.state === "loading") return { state: "loading" };
    if (state?.state === "failed") return { state: "failed", message: state.message ?? "" };
    const probe = store.probes?.[key];
    return probe ? { state: "probed", count: probe.count } : { state: "unknown" };
  };
  if (!isCallId(id)) return own(id);
  const node = resolveCall(store.trees, id);
  if (!node) {
    // the owner's tree is held but the call is not in it: it is gone, nothing is under it. Not held: what the owner's state says
    const owner = parseCallId(id)?.owner ?? id;
    return store.trees[owner] ? { state: "known", children: [] } : own(owner);
  }
  if (node.children.length > 0 || !node.marks.includes("cut") || node.key === null) {
    // inside a graft the analyzer saw none of what is above it: only a caller that knows the drawn path can check it
    return { state: "known", children: drawn ? notEntering(node.children, new Set(drawn)) : node.children };
  }
  const grafted = own(node.key);
  return grafted.state === "known" ? { ...grafted, children: notEntering(grafted.children, new Set(drawn ?? pathOf(store.trees, id))) } : grafted;
}

/** What a card shows about its calls (docs/16-ui-redesign/04-node-cards.md §1, 05 §3.1). */
export interface CallsLook {
  /** a chevron to open them */
  chevron: boolean;
  /** `+N` in the footer of a closed card */
  plus: number | null;
}

/**
 * `readable`: the card's calls are never asked for by the canvas itself (its language loads the project first, docs/43 §4.3), so an unknown one has a
 * chevron, or nothing could ever be opened.
 *
 * Unknown: an empty slot (no chevron, nothing said). Probed or known: a chevron when there is something to open and `+N` while closed. Loading: the chevron is there (the user opened it); failed: it stays, so there is a way to try again. `open`: the card is open.
 */
export function callsLook(calls: Calls, open: boolean, readable = false): CallsLook {
  const some = (n: number): CallsLook => (n > 0 ? { chevron: true, plus: open ? null : n } : { chevron: false, plus: null });
  switch (calls.state) {
    case "unknown":
      return { chevron: readable, plus: null };
    case "loading":
    case "failed":
      return { chevron: true, plus: null };
    case "probed":
      return some(calls.count);
    case "known":
      return some(calls.children.length);
  }
}

// ── what the host should have (05 §2) ───────────────────────────────────────────────────────────────────────────────

export interface Wanted {
  key: string;
  /** `open`: an open card or the last focus step; `cut`: the callee of an open call node the walk stopped at; `prefetch`: the selected one, so a first click is instant */
  reason: "open" | "cut" | "prefetch";
}

/**
 * Who owns a call tree (`ownsCalls`: the canvas draws its calls under it): a function, and a class only when it has no `__init__` of its own (R7: a class's own calls are under its `__init__` row; a class
 * with an inherited `__init__` and no child of its own is its own entry, because its tree is what the inherited one calls, 14 §10.1).
 */
export const ownsCalls = (n: TreeNode | undefined): n is TreeNode => n !== undefined && (n.kind === "function" || (n.kind === "class" && !n.children.some((c) => c.name === "__init__")));
const isEntry = ownsCalls;

/**
 * `noPrefetch`: the keys whose tree only a click may ask for (a language that loads its project first; also every key while it is not known which
 * languages do). The call trees to have, in the order to fetch them: first what is drawn open (in every context, in the order of `session.order`), then the
 * callees of open call nodes that were cut, then the selected function of the active context. Each key once; a closed card is no longer in it.
 * Only a function, or a class without an `__init__` of its own, owns a tree (`isEntry`).
 */
export function wantedCalls(session: Session, tree: TreeNode, trees: TreeStore["trees"], noPrefetch: (key: string) => boolean = () => false): Wanted[] {
  const out: Wanted[] = [];
  const seen = new Set<string>();
  const add = (key: string | undefined, reason: Wanted["reason"]) => {
    if (key === undefined || seen.has(key) || !isEntry(findNode(tree, key))) return;
    seen.add(key);
    out.push({ key, reason });
  };
  const cut: string[] = [];
  for (const id of session.order) {
    const c = session.contexts[id];
    for (const open of openOf(c)) {
      if (!isCallId(open)) add(open, "open");
      else {
        const owner = parseCallId(open)?.owner;
        add(owner, "open");
        const node = resolveCall(trees, open);
        if (node && node.key !== null && node.children.length === 0 && node.marks.includes("cut")) cut.push(node.key);
      }
    }
    add(c.focus[c.focus.length - 1], "open");
  }
  cut.forEach((key) => add(key, "cut"));
  const selected = session.contexts[session.active]?.selected;
  if (selected !== null && selected !== undefined && !isCallId(selected) && !noPrefetch(selected)) add(selected, "prefetch");
  return out;
}

/** One choice of the list that Go to Call Site shows when a call has several sites (04 §2.1): the line, the file, and the line's own text. */
export function siteChoice(site: OpenableSite, parentPath: string | null, lineText: string): { label: string; description: string; detail: string } {
  return { label: siteLabel(site), description: site.path === parentPath ? "" : site.path, detail: lineText.trim() };
}

/**
 * The prefetch is for a selected card the user can see: one scrolled off screen is not asked for (03 §6.1). What is open or cut is a part of the drawing
 * (which the card budget bounds), so it is always wanted. `onScreen`: the keys of the function and class cards the page last said are on screen.
 */
export const wantedOnScreen = (wanted: readonly Wanted[], onScreen: readonly string[]): Wanted[] => wanted.filter((w) => w.reason !== "prefetch" || onScreen.includes(w.key));
