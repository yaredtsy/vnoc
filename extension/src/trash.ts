import * as vscode from "vscode";

import type { TrashInfo } from "@vnoc/shared/messages";

// Empty Trash (docs/11-missing-relink-remove.md §5): the only permanent delete in V-NOC, and it goes to the OS trash where there is one, which is why it is VS Code's side's. Remove and Restore
// are `host/commands/missing.ts`.

/** Empty Trash, after one question. Resolves to whether it was emptied. */
export async function emptyTrash(core: { request<T>(method: string, params?: object): Promise<T> }, stillMissing = 0): Promise<boolean> {
  const { folder, entries, bytes } = await core.request<TrashInfo>("vnoc/trashInfo");
  if (entries === 0) {
    void vscode.window.showInformationMessage(
      stillMissing > 0
        ? `V-NOC: nothing has been removed, so the trash is empty. ${stillMissing} Missing ${stillMissing === 1 ? "doc is" : "docs are"} still there: use Remove… on a row, or Remove All Missing….`
        : "V-NOC: the trash is empty.",
    );
    return false;
  }
  const answer = await vscode.window.showWarningMessage(
    `Empty V-NOC's trash? ${entries} removed ${entries === 1 ? "node" : "nodes"}, ${size(bytes)}.`,
    { modal: true, detail: "They go to the system trash if there is one. After that they cannot be restored from V-NOC." },
    "Empty Trash",
  );
  if (answer !== "Empty Trash") return false;
  const target = vscode.Uri.file(folder);
  try {
    await vscode.workspace.fs.delete(target, { recursive: true, useTrash: true });
  } catch {
    // no system trash here (a remote window, a container): ask once more, then delete for good
    const sure = await vscode.window.showWarningMessage("There is no system trash here. Delete the removed docs for good?", { modal: true }, "Delete Permanently");
    if (sure !== "Delete Permanently") return false;
    await vscode.workspace.fs.delete(target, { recursive: true, useTrash: false });
  }
  return true;
}

function size(bytes: number): string {
  return bytes < 1024 ? `${bytes} B` : bytes < 1024 * 1024 ? `${(bytes / 1024).toFixed(1)} KB` : `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}
