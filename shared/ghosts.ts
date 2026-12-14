// The plan's ghosts laid into the structure's tree (docs/29-tasks/screens/02 §7, build/05 TK25). The core says where each stands (`vnoc/tasksOnCode`: `parent`, in the order of the plan); this only
// hangs each under the node it names, after that node's real children. It decides nothing: no ghost is moved, none is dropped for being in the wrong place, and the code's nodes are not changed.
// Pure, so the host (the session's tree) and the pages use the same code and it is tested without either.

import type { TreeNode } from "./messages";
import type { TaskGhost } from "./tasks";

/** A ghost as a node of the structure's tree: its own `id` (its address), the kind and name the core gave, and no range, no docs and no ID: it is not code. */
export function ghostNode(ghost: TaskGhost, children: TreeNode[] = []): TreeNode {
  return {
    id: ghost.id,
    kind: ghost.kind as TreeNode["kind"],
    name: ghost.name,
    path: ghost.path,
    qualname: ghost.qualname,
    range: null,
    syntax_error: false,
    node_id: null,
    docs: 0,
    link: null,
    children,
    planned: true,
  };
}

/**
 * `root` with each ghost hung under its parent, after the parent's real children and after the ghosts that come before it in the list. A ghost whose parent is a ghost goes under that one; one whose parent is
 * nowhere in the tree is left out. Nodes that have no ghost under them are the same objects as before (a tree of ten thousand nodes is not copied for a few ghosts). With none, `root` itself.
 */
export function graftGhosts(root: TreeNode, ghosts: readonly TaskGhost[]): TreeNode {
  if (ghosts.length === 0) return root;
  const under = new Map<string, TaskGhost[]>();
  for (const ghost of ghosts) {
    const list = under.get(ghost.parent);
    if (list) list.push(ghost);
    else under.set(ghost.parent, [ghost]);
  }
  const hang = (parent: string): TreeNode[] => (under.get(parent) ?? []).map((g) => ghostNode(g, hang(g.id)));
  const walk = (node: TreeNode): TreeNode => {
    let changed = false;
    const kids = node.children.map((child) => {
      const next = walk(child);
      if (next !== child) changed = true;
      return next;
    });
    const extra = hang(node.id);
    if (!changed && extra.length === 0) return node;
    return { ...node, children: [...kids, ...extra] };
  };
  return walk(root);
}
