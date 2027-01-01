import * as vscode from "vscode";

import { fitsKind } from "@vnoc/host/commands/missing.ts";
import type { MissingNode, TreeNode } from "@vnoc/shared/messages";

// Attach a Missing Doc Here… (docs/11-missing-relink-remove.md §3): on the new code (a row, a card, the editor's menu), pick the Missing doc (those of that kind, and those that do not say).
// The other way in, and what moves the docs, are `host/commands/missing.ts`.

const ICON: Record<TreeNode["kind"], string> = { folder: "folder", file: "file", class: "symbol-class", function: "symbol-function" };

const nameOf = (m: MissingNode) => m.qualname || m.path;

/** Asks which Missing doc belongs to this node. Resolves to whether the docs moved. */
export async function attachMissingHere(relinkTo: (missing: MissingNode, node: TreeNode) => Promise<boolean>, missing: MissingNode[], node: TreeNode): Promise<boolean> {
  if (node.node_id !== null) throw new Error(`${node.name} already has its own docs.`);
  const fits = missing.filter((m) => fitsKind(m, node.kind));
  if (fits.length === 0) {
    void vscode.window.showInformationMessage(`V-NOC: no Missing doc is for a ${node.kind}.`);
    return false;
  }
  const items = fits.map((m) => ({ label: nameOf(m), description: `${m.qualname ? `${m.path} · ` : ""}${m.docs} ${m.docs === 1 ? "doc" : "docs"}`, iconPath: new vscode.ThemeIcon(m.kind ? ICON[m.kind as TreeNode["kind"]] ?? "question" : "question"), missing: m }));
  const picked = await vscode.window.showQuickPick(items, { title: `Attach a Missing doc to ${node.name}`, placeHolder: "Which doc belongs here?", matchOnDescription: true, ignoreFocusOut: true });
  return picked ? relinkTo(picked.missing, node) : false;
}
