import * as path from "path";

import type { DocFormat } from "@vnoc/shared/docFormat.ts";
import type { Requests, TreeNode } from "@vnoc/shared/messages";
import { MISSING_PIN, allNodes, findNode, repoPathOfId } from "@vnoc/shared/tree.ts";

import { NEEDS_A_TITLE, addDocBox, resolveTitle, startLine } from "../addDocBox.ts";
import { nodeName } from "../saveDraft.ts";
import type { Pieces } from "./index.ts";
import { askWithDocument } from "./writtenId.ts";

// A doc added to a node, the ID of a node written into its code again, and a doc asked for from outside the docs page: a row of the search, a link of a tour's step. The core does
// the work (an ID line in the code, then `.vnoc/`); this file is only the conversation with the person.

interface ProjectInfo {
  initialized: boolean;
  markers: boolean;
}

/** `vnoc/attach`'s params (`crates/vnoc/src/protocol.rs`, `AttachParams`), without its document. `format` is left out for a note: an older core knows only notes. */
interface AttachParams {
  key: string;
  title: string;
  markers?: boolean;
  format?: DocFormat;
}

interface AttachResult {
  id: string;
  doc: string;
  id_in_code: boolean;
  notice: string | null;
}

interface WriteIdResult {
  written: boolean;
  notice: string | null;
}

/** What the first-attach question says V-NOC will write, by kind of node. */
const MARKER: Record<TreeNode["kind"], string> = {
  function: "an ID line in {name}'s code",
  class: "an ID line in {name}'s code",
  file: "a `# FileID:` comment at the top of {name}",
  folder: "a .vnoc-id file to the folder {name}",
};

export function docCommands({ core, editor, docs, docAdded }: Pieces) {
  /**
   * The title box, with one button that switches between a Markdown note (the default every time) and an HTML page. Resolves to the title without its ending and the kind (the ending decides when
   * the title has one, the button when it has not: `resolveTitle`), or `undefined` when the box is dismissed: nothing has been written.
   */
  async function askTitle(name: string, value: string): Promise<{ title: string; kind: DocFormat } | undefined> {
    const buttonAfter = (presses: number): DocFormat => (presses % 2 === 0 ? "md" : "html");
    const typed = await editor.dialogs.input({
      value,
      words: (text, presses) => {
        const { title, kind } = resolveTitle(text, buttonAfter(presses));
        const box = addDocBox(kind, name);
        return { title: box.title, prompt: box.prompt, problem: title ? undefined : NEEDS_A_TITLE, button: { icon: box.icon, tooltip: box.tooltip } };
      },
    });
    return typed && resolveTitle(typed.value, buttonAfter(typed.choice));
  }

  /**
   * "Add doc" (07-ui/02-design.md, docs/36-html-docs.md §3) for a node of `vnoc/structure`: ask for a title, ask the once-per-project question, let the core attach, open the new doc. A node's
   * first doc is pre-filled with "Overview", later ones start empty. Resolves to whether a doc was added. Failures are shown to the person here.
   */
  async function addDoc(gitRoot: string, node: TreeNode): Promise<boolean> {
    try {
      const key = node.id;
      // the node's own name, from the core's outline; the key's last dot only when the node has none
      const name = nodeName(key, node.name);

      const asked = await askTitle(name, node.docs === 0 ? "Overview" : "");
      if (asked === undefined) return false; // nothing has been written
      const { title, kind } = asked;

      // the one time V-NOC edits the person's code without being asked in so many words
      let markers: boolean | undefined;
      if (!(await core.request<ProjectInfo>("vnoc/projectInfo")).initialized) {
        const answer = await editor.dialogs.confirm(`V-NOC will add ${MARKER[node.kind].replace("{name}", name)} and create a .vnoc/ folder in this repository.`, ["Add doc", "Add without ID"]);
        if (!answer) return false;
        markers = answer === "Add doc";
      }

      const document = node.kind === "folder" ? undefined : await editor.files.open(path.join(gitRoot, key.split("::")[0]));
      // `format` is sent for a page only: a note is what an older core does, and it gets exactly what it always got
      const params: AttachParams = { key, title, ...(kind === "html" ? { format: "html" as const } : {}), markers };
      const result = await askWithDocument(document, (sent) => core.request<AttachResult>("vnoc/attach", { ...params, document: sent }), (r) => r.id_in_code);
      if (result.notice) void editor.dialogs.say("warn", `V-NOC: ${result.notice}`);

      await editor.show.newDoc(node.id, result.doc, startLine(kind, await editor.files.text(result.doc)));
      return true;
    } catch (e) {
      void editor.dialogs.say("error", `V-NOC: ${(e as Error).message ?? e}`);
      return false;
    }
  }

  /** The "Add doc" flow for the node with this key (a sidebar item, or a card on the canvas). Resolves to whether a doc was added. */
  async function addDocTo(key: string): Promise<boolean> {
    const structure = core.tree ? undefined : await core.loadStructure();
    const root = core.gitRoot ?? structure!.git_root;
    const node = findNode(core.tree!, key);
    if (!node || node.id === "/") throw new Error("That node is not in the structure any more.");
    const added = await addDoc(root, node);
    if (added) docAdded();
    return added;
  }

  /** Write ID (docs/11-missing-relink-remove.md §4): a node found by name gets its ID back in the code. The core decides and refuses with a reason. Resolves to whether the ID was written. */
  async function writeId(gitRoot: string, node: TreeNode): Promise<boolean> {
    const document = node.kind === "folder" ? undefined : await editor.files.open(path.join(gitRoot, repoPathOfId(node.id)));
    const result = await askWithDocument(document, (sent) => core.request<WriteIdResult>("vnoc/writeId", { key: node.id, document: sent }), (r) => r.written);
    if (result.notice) void editor.dialogs.say("warn", `V-NOC: ${result.notice}`);
    if (result.written) void editor.dialogs.say("info", `V-NOC: the ID of ${node.name} is in the code again.`);
    return result.written;
  }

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

  return { addDocTo, writeId, showDoc, showDocLink };
}
