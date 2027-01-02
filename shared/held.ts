// One draft for the same lines (docs/38-standalone/04-the-shell.md §5): a node that has a draft elsewhere takes no typing, and neither does a node inside it or
// around it, or the second of the two saves would be a conflict that the person made with themselves. What is inside what, the tree says, never the text of an
// id: each language writes its ids in its own way. Pure, so the table is tested; the cards and the code editor both ask it.

import type { TreeNode } from "./messages.ts";

/** Each node's parent, by the tree: read once for a tree, as it is asked for at every key that is typed. */
const parents = new WeakMap<TreeNode, Map<string, string>>();

function parentsOf(root: TreeNode): Map<string, string> {
  let map = parents.get(root);
  if (map) return map;
  map = new Map();
  const left = [root];
  for (let node = left.pop(); node; node = left.pop()) {
    for (const child of node.children) {
      map.set(child.id, node.id);
      left.push(child);
    }
  }
  parents.set(root, map);
  return map;
}

/** The ids around a node, the nearest first. None for one that is not in the tree. */
function around(root: TreeNode, id: string): string[] {
  const map = parentsOf(root);
  const out: string[] = [];
  for (let at = map.get(id); at !== undefined; at = map.get(at)) out.push(at);
  return out;
}

/** Which of `held`, the nodes that have a draft, keeps the node `key` from typing: itself; else the nearest one around it; else the first one inside it; null: none. */
export function heldBy(root: TreeNode | null | undefined, key: string, held: readonly string[]): string | null {
  if (held.length === 0) return null;
  if (held.includes(key)) return key;
  if (!root) return null;
  return around(root, key).find((id) => held.includes(id)) ?? held.find((id) => around(root, id).includes(key)) ?? null;
}

/** Where the draft that holds a node is. */
export type HeldIn = "another card" | "a card" | "the code editor";

/** The line that says so. `name`: of the node that has the draft, when it is not the one that is shown. */
export const heldText = (where: HeldIn, name: string | null): string => (name === null ? `Being edited in ${where}` : `${name} is being edited in ${where}`);
