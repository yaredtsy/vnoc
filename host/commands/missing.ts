import * as path from "path";

import type { DocInfo, MissingNode, MovePlan, Problem, TrashItem, TreeNode } from "@vnoc/shared/messages";
import { allNodes, repoPathOfId } from "@vnoc/shared/tree.ts";

import type { Pieces } from "./index.ts";
import { askWithDocument } from "./writtenId.ts";

// What the rows of NEEDS ATTENTION do: a Problem's click, Relink, Remove and Restore (docs/11-missing-relink-remove.md §3, §5). The core plans and refuses; the side does the move, so a
// doc of that node open in a tab follows it. `moveToTrash` and `restoreEntry` have no questions in them: the others wrap them with the conversation, and the window suite calls them as
// they are. Emptying the trash is the side's: it needs the system's trash.

interface RelinkResult {
  written: "id" | "anchorOnly";
  notice: string | null;
}

const ICON: Record<TreeNode["kind"], string> = { folder: "folder", file: "file", class: "symbol-class", function: "symbol-function" };

/** A Missing node of this kind, or one that does not say its kind (an older `node.toml`). */
export const fitsKind = (missing: MissingNode, kind: TreeNode["kind"]) => missing.kind === null || missing.kind === kind;

/** Whether a node of the tree can take a Missing node's docs: the same kind (any, when it does not say), and no docs of its own. */
export const canTake = (missing: MissingNode, node: TreeNode, root: TreeNode) => node.id !== root.id && node.node_id === null && fitsKind(missing, node.kind);

const nameOf = (m: MissingNode) => m.qualname || m.path;

export function missingCommands({ core, editor }: Pieces) {
  /** Where a problem's click goes. A folder is shown where the side shows folders, never opened as a document. */
  async function openProblem(problem: Problem): Promise<"revealed" | "opened" | "nowhere"> {
    if (!problem.file) return "nowhere";
    const file = path.normalize(problem.file);
    const kind = await editor.files.kind(file);
    if (kind === undefined) throw new Error(`${problem.file} is not there any more.`);
    if (kind === "folder") {
      await editor.show.folder(file);
      return "revealed";
    }
    const start = { line: problem.line ?? 0, character: 0 };
    await editor.show.code(file, { start, end: start }, { here: true });
    return "opened";
  }

  /** Moves a Missing node's docs to `node`, with the node's open document: the file the ID is written into. A folder has none. */
  async function relinkTo(gitRoot: string, missing: MissingNode, node: TreeNode): Promise<boolean> {
    // the file is named by the node's `id`, which starts at the git root (`node.path` is relative to the opened folder, which can be a subfolder of the repo)
    const document = node.kind === "folder" ? undefined : await editor.files.open(path.join(gitRoot, repoPathOfId(node.id)));
    const result = await askWithDocument(document, (sent) => core.request<RelinkResult>("vnoc/relink", { id: missing.id, to: node.id, document: sent }), (r) => r.written === "id");
    if (result.notice) void editor.dialogs.say("warn", `V-NOC: ${result.notice}`);
    void editor.dialogs.say("info", `V-NOC: the docs of ${nameOf(missing)} are now on ${node.name}.`);
    return true;
  }

  /** Relink… on a Missing row: asks for the new place. Resolves to whether the docs moved. */
  async function relinkMissing(gitRoot: string, missing: MissingNode, root: TreeNode): Promise<boolean> {
    const items = allNodes(root)
      .filter((n) => canTake(missing, n, root))
      .map((node) => ({ label: node.name, description: node.range ? `${node.path}:${node.range.start.line + 1}` : node.path, icon: ICON[node.kind], node }));
    if (items.length === 0) {
      void editor.dialogs.say("info", `V-NOC: there is no ${missing.kind ?? "node"} without docs to move ${nameOf(missing)} to.`);
      return false;
    }
    const picked = await editor.dialogs.pick(items, { title: `Relink ${nameOf(missing)}`, placeholder: "Where is it now? Find it by name or path", match: ["description"] });
    return picked ? relinkTo(gitRoot, missing, picked.node) : false;
  }

  /** The node folders move as one. A refusal (or a failure) is an error: the core has written only empty entries, which the next listing removes. */
  async function move(plans: MovePlan[]): Promise<void> {
    await editor.files.move(plans);
    // `.vnoc/` is at the git root, which can be above the opened folder: then the side's file watcher never sees the move, so the core is told, once
    await core.notify("vnoc/filesChanged", { paths: plans.flatMap((plan) => [plan.from, plan.to]) });
  }

  /** Remove, without the question: the core's plan (it refuses an ID that is not Missing), then the move. */
  async function moveToTrash(id: string): Promise<void> {
    await move([await core.request<MovePlan>("vnoc/trash", { id })]);
  }

  /**
   * Remove for several nodes, as one move and one message to the core (one index update, not one per node). A node that is not Missing any more is skipped.
   * Resolves to how many moved.
   */
  async function moveAllToTrash(ids: string[]): Promise<number> {
    const plans: MovePlan[] = [];
    for (const id of ids) {
      try {
        plans.push(await core.request<MovePlan>("vnoc/trash", { id }));
      } catch {
        // the core refused: it is not Missing any more
      }
    }
    if (plans.length > 0) await move(plans);
    return plans.length;
  }

  /** Restore, without the question: the core works out where the node goes back to (and refuses when docs are there), then the move. */
  async function restoreEntry(entry: string): Promise<void> {
    await move([await core.request<MovePlan>("vnoc/restorePlan", { entry })]);
  }

  /** Remove… on a Missing row. Resolves to whether the docs were removed. */
  async function removeMissing(missing: MissingNode): Promise<boolean> {
    const docs = await core.request<DocInfo[]>("vnoc/docs", { id: missing.id });
    const answer = await editor.dialogs.confirm(
      `Remove the docs of ${nameOf(missing)}?`,
      ["Remove"],
      `${docs.length === 0 ? "It has no doc files." : docs.map((d) => `• ${d.file}`).join("\n")}\n\nThe docs move to V-NOC's trash on this computer. The deletion shows in git; commit it to remove them for everyone. "Restore Removed Doc…" brings them back.`,
      true,
    );
    if (answer !== "Remove") return false;
    await moveToTrash(missing.id);
    return true;
  }

  /** Remove All Missing…: one question, then every Missing node goes to the trash. Resolves to how many were removed. */
  async function removeAllMissing(): Promise<number> {
    const missing = core.missing;
    if (missing.length === 0) {
      void editor.dialogs.say("info", "V-NOC: nothing is Missing.");
      return 0;
    }
    const answer = await editor.dialogs.confirm(
      `Remove the docs of ${missing.length} Missing ${missing.length === 1 ? "node" : "nodes"}?`,
      ["Remove"],
      "Their docs move to V-NOC's trash. Restore Removed Doc… brings them back.",
      true,
    );
    if (answer !== "Remove") return 0;
    const removed = await moveAllToTrash(missing.map((m) => m.id));
    if (removed > 0) void editor.dialogs.say("info", `V-NOC: ${removed} removed. Restore Removed Doc… brings them back.`);
    return removed;
  }

  /** Restore Removed Doc…: pick one removed node. Resolves to whether it was restored. */
  async function restoreRemoved(): Promise<boolean> {
    const entries = await core.request<TrashItem[]>("vnoc/trashList");
    if (entries.length === 0) {
      void editor.dialogs.say("info", "V-NOC: nothing has been removed.");
      return false;
    }
    const picked = await editor.dialogs.pick(
      entries.map((e) => ({ label: e.name, description: `${e.docs} ${e.docs === 1 ? "doc" : "docs"} · removed ${e.removed_at.replace("T", " ").replace("Z", " UTC")}`, entry: e })),
      { title: "Restore Removed Doc", placeholder: "Which one?", match: ["description"] },
    );
    if (!picked) return false;
    await restoreEntry(picked.entry.entry);
    void editor.dialogs.say("info", `V-NOC: the docs of ${picked.entry.name} are back. If the code is gone, they show under Missing.`);
    return true;
  }

  /** Attach a Missing Doc Here…: asks which Missing doc (those of the node's kind, and those that do not say) belongs to it. Resolves to whether the docs moved. */
  async function attachMissingHere(gitRoot: string, node: TreeNode): Promise<boolean> {
    if (node.node_id !== null) throw new Error(`${node.name} already has its own docs.`);
    const fits = core.missing.filter((m) => fitsKind(m, node.kind));
    if (fits.length === 0) {
      void editor.dialogs.say("info", `V-NOC: no Missing doc is for a ${node.kind}.`);
      return false;
    }
    const items = fits.map((m) => ({ label: nameOf(m), description: `${m.qualname ? `${m.path} · ` : ""}${m.docs} ${m.docs === 1 ? "doc" : "docs"}`, icon: m.kind ? (ICON[m.kind as TreeNode["kind"]] ?? "question") : "question", missing: m }));
    const picked = await editor.dialogs.pick(items, { title: `Attach a Missing doc to ${node.name}`, placeholder: "Which doc belongs here?", match: ["description"] });
    return picked ? relinkTo(gitRoot, picked.missing, node) : false;
  }

  return { openProblem, attachMissingHere, relinkMissing, moveToTrash, moveAllToTrash, restoreEntry, removeMissing, removeAllMissing, restoreRemoved };
}
