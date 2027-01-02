// What the code editor of the browser shows (docs/38-standalone/04-the-shell.md §5), and where in it. Pure: no Monaco, no React, no `vscode`.

import { type CallFacts, type CallId, isCallId } from "@vnoc/shared/calls.ts";
import { docsNode } from "@vnoc/shared/docsFollow.ts";
import { matchLines } from "@vnoc/shared/indent.ts";
import type { Position, Range, TreeNode } from "@vnoc/shared/messages.ts";
import { allNodes, findNode, pathTo, repoPathOfId } from "@vnoc/shared/tree.ts";

/** What was asked for last: the node that is selected, or a place in a file (`showCode`, which selects nothing). `n` is new each time, so a place is gone to once. */
export type Target = { n: number } & ({ from: "selection"; id: string } | { from: "place"; path: string; range: Range | null; whole?: boolean; keep?: boolean });

export interface Follow {
  target: Target | null;
  /** the selection as it was last seen; `undefined` before the first */
  selected: string | null | undefined;
}

/**
 * The selection as the session has it now. It counts when it *changes*: the first one seen changes nothing when there is something to show already (a page that was
 * loaded again, a `showCode` that came first), and a selection that is empty leaves what is there.
 */
export function selectionSeen(was: Follow, selected: string | null): Follow {
  if (was.selected === selected) return was;
  const first = was.selected === undefined;
  if (selected === null || (first && was.target !== null)) return { ...was, selected };
  return { selected, target: { from: "selection", id: selected, n: next(was) } };
}

/** `showCode`, or a click of the page's own: a place, whatever is selected. */
export const placeShown = (was: Follow, path: string, range: Range | null, whole = false, keep = false): Follow => ({
  ...was,
  target: { from: "place", path, range, ...(whole ? { whole } : {}), ...(keep ? { keep } : {}), n: next(was) },
});

/** A node asked for by the page itself (a crumb): it is shown even when it is selected already. */
export const nodeShown = (was: Follow, id: string): Follow => ({ ...was, target: { from: "selection", id, n: next(was) } });

const next = (was: Follow) => (was.target?.n ?? 0) + 1;

// ── a target, against the tree ───────────────────────────────────────────────────────────────────────────────────────

export type Resolved =
  /** nothing to show for it (a folder, a call of code outside the project, a call whose tree is not here yet): what is there stays */
  | { kind: "keep" }
  /** `node`: a file, a class or a function. `path`: its file. `place`: where in the file to look */
  | { kind: "node"; node: TreeNode; place: Range | null }
  /** a file that has no node in the tree: shown whole */
  | { kind: "file"; path: string; place: Range | null }
  /** a node that was asked for is not in the tree any more */
  | { kind: "gone"; id: string; path: string };

const before = (a: Position, b: Position) => a.line < b.line || (a.line === b.line && a.character < b.character);
const same = (a: Position, b: Position) => a.line === b.line && a.character === b.character;
const empty = (range: Range) => same(range.start, range.end);

/**
 * The node of a file's place: the one that begins exactly there, else the innermost one that holds it, else the file. Characters count too (TypeScript has a class and
 * its method on one line). An empty place at the first column is the line: a method that is indented on its first line holds it.
 */
function nodeAt(file: TreeNode, range: Range): TreeNode {
  const line = empty(range) && range.start.character === 0;
  let exact: TreeNode | undefined;
  let holds: TreeNode = file;
  for (const node of allNodes(file)) {
    const at = node.range;
    if (!at || node === file) continue;
    if (same(at.start, range.start)) exact = node;
    const start = line && at.start.line === range.start.line ? { line: at.start.line, character: 0 } : at.start;
    if (!before(range.start, start) && !before(at.end, range.end)) holds = node; // parents come before children: the last one is the innermost
  }
  return exact ?? holds;
}

/**
 * What the last target gave: a target that was resolved once is followed by its node, as the range of a place says nothing of the file after it changed. The page
 * keeps it with the target, so that a page that is loaded again shows the same node (`state.ts`).
 */
export interface Found {
  n: number;
  id: string | null;
  path: string;
}

export function resolve(root: TreeNode, target: Target, facts: (call: CallId) => CallFacts | null, last?: Found): Resolved {
  // the same target again: its node, by its key. No place comes with it: the page went there when the target was new
  if (last?.n === target.n && last.id !== null) {
    const node = findNode(root, last.id);
    return node ? { kind: "node", node, place: null } : { kind: "gone", id: last.id, path: last.path };
  }
  if (target.from === "place") {
    const file = allNodes(root).find((n) => n.kind === "file" && n.path === target.path);
    if (!file) return { kind: "file", path: target.path, place: target.range };
    const node = target.range === null || target.whole ? file : nodeAt(file, target.range);
    return { kind: "node", node, place: target.range };
  }
  const node = docsNode({ pinned: null, source: "selection", selected: target.id, cursorNode: null, root, facts });
  if (node) return node.kind === "folder" ? { kind: "keep" } : { kind: "node", node, place: null };
  // nothing: a call that gives no node leaves what is there; a node that is not in the tree is gone
  const key = isCallId(target.id) ? facts(target.id)?.callee.key : target.id;
  if (key === null || key === undefined) return { kind: "keep" };
  return { kind: "gone", id: key, path: last?.n === target.n ? last.path : repoPathOfId(key) };
}

/** The crumbs of a node: the folders as text, then the file, the classes and the functions, each a way to its node. */
export function crumbsOf(root: TreeNode, id: string): { folders: string[]; nodes: TreeNode[] } {
  const way = (pathTo(root, id) ?? []).slice(1); // without the project
  return { folders: way.filter((n) => n.kind === "folder").map((n) => n.name), nodes: way.filter((n) => n.kind !== "folder") };
}

// ── a place in the text that is shown ────────────────────────────────────────────────────────────────────────────────

/** The text that is shown: its first line is `start.line` of the file at `start.character`, and `removed[i]` characters were taken off the start of line `i`. */
export interface Shown {
  start: Position;
  removed: readonly number[];
}

/** How many characters `dedent` took off each line: what the first line's `prefix` has, as far as the line has it. */
export function removedFrom(raw: string, prefix: string): number[] {
  return raw.split(/\r?\n/).map((line, i) => (i === 0 ? 0 : Math.min(prefix.length, line.length - line.trimStart().length)));
}

/** A position of the file in the shown text, from 1, as Monaco counts. One outside the text is brought into it (the caller clamps the column to the line). */
export function inText(shown: Shown, at: Position): { lineNumber: number; column: number } {
  const line = Math.max(0, Math.min(at.line - shown.start.line, shown.removed.length - 1));
  const off = line === 0 ? shown.start.character : shown.removed[line];
  return { lineNumber: line + 1, column: Math.max(1, at.character - off + 1) };
}

// ── new text from the disk ───────────────────────────────────────────────────────────────────────────────────────────

export interface Edit {
  range: { startLineNumber: number; startColumn: number; endLineNumber: number; endColumn: number };
  text: string;
}

/** What makes `was` into `now` (both with `\n`), a part at a time, so that the cursor, the scroll and the folds of the lines that did not change stay. */
export function editsBetween(was: string, now: string): Edit[] {
  if (was === now) return [];
  const a = was.split("\n");
  const b = now.split("\n");
  const match = matchLines(a, b);
  const edits: Edit[] = [];
  const whole = (i: number) => a[i - 1].length + 1; // the column after line i, from 1
  let i = 0;
  let j = 0;
  while (i < a.length || j < b.length) {
    if (i < a.length && match[i] === j) {
      i++;
      j++;
      continue;
    }
    // the lines up to the next pair
    let to = i;
    while (to < a.length && match[to] < j) to++;
    const until = to < a.length ? match[to] : b.length;
    const lines = b.slice(j, until);
    if (to < a.length) edits.push({ range: { startLineNumber: i + 1, startColumn: 1, endLineNumber: to + 1, endColumn: 1 }, text: lines.map((l) => `${l}\n`).join("") });
    else if (i === 0) edits.push({ range: { startLineNumber: 1, startColumn: 1, endLineNumber: a.length, endColumn: whole(a.length) }, text: lines.join("\n") });
    else edits.push({ range: { startLineNumber: i, startColumn: whole(i), endLineNumber: a.length, endColumn: whole(a.length) }, text: lines.map((l) => `\n${l}`).join("") });
    i = to;
    j = until;
  }
  return edits;
}
