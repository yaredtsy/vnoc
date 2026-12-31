import * as path from "path";

import type { Requests } from "@vnoc/shared/messages";
import { MISSING_PIN, allNodes } from "@vnoc/shared/tree.ts";

import type { Pieces } from "./index.ts";

// A doc asked for from outside the docs page: a row of the search, a link of a tour's step.

export function docCommands({ core, editor, docs }: Pieces) {
  /**
   * A doc row of the search was picked (`Requests.showDoc`). The page revealed the node and sent the click already. A node in the tree: the docs page pinned to it with the doc chosen.
   * A Missing node: the page pinned to it the way *Needs attention* does. Neither: its code was not read, there is nothing to pin, and the doc's file opens in an editor.
   */
  async function showDoc({ node, nodeId, missing, path: file }: Requests["showDoc"]["params"]): Promise<void> {
    if (node !== null) editor.pages.openDocs(node, file);
    else if (missing) editor.pages.openDocs(MISSING_PIN + nodeId, file);
    else await docs.open(file);
  }

  /**
   * A click on a doc link of a tour's step (docs/39 §3). The path is checked as any doc path is (`Docs.resolve`: inside `.vnoc/nodes/`, `.md` or `.html`); the node's ID is the folder's name.
   * Where the search was told by the core whether the node is in the tree and whether it is Missing (`SearchDoc.node`, `.missing`), the host reads the same two things it holds: the tree
   * (`TreeNode.node_id`) and the Missing list (`Core.missing`). Then it is `showDoc`. A doc that is no longer on disk: a warning, and nothing opens.
   */
  async function showDocLink({ path: link }: Requests["showDocLink"]["params"]): Promise<void> {
    const structure = core.tree ? undefined : await core.loadStructure();
    const root = core.gitRoot ?? structure!.git_root;
    const file = docs.resolve(path.join(root, ...link.split("/")));
    if (!(await editor.files.exists(file))) {
      void editor.dialogs.say("warn", `V-NOC: the doc this tour links to is gone: ${link}`);
      return;
    }
    const nodeId = path.basename(path.dirname(file));
    const tree = core.tree ?? structure!.root;
    const node = allNodes(tree).find((n) => n.node_id === nodeId);
    await showDoc({ node: node?.id ?? null, nodeId, missing: core.missing.some((m) => m.id === nodeId), path: file });
  }

  return { showDoc, showDocLink };
}
