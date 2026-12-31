import * as path from "path";
import * as vscode from "vscode";

import type { DocFormat } from "@vnoc/shared/docFormat.ts";
import type { TreeNode } from "@vnoc/shared/messages";

import { NEEDS_A_TITLE, addDocBox, otherKind, resolveTitle, startLine } from "@vnoc/host/addDocBox.ts";
import { nodeName } from "@vnoc/host/saveDraft.ts";

// "Add doc" (07-ui/02-design.md, docs/36-html-docs.md §3): ask for a title (and, with one button on the box, for a note or an HTML page), ask the once-per-project question, let the core attach, open the new doc.
// The core does the work (an ID line in the code, then `.vnoc/`); this file is only the conversation with the user.

type Request = <T>(method: string, params?: object) => Promise<T>;

interface ProjectInfo {
  initialized: boolean;
  markers: boolean;
}

/** `vnoc/attach`'s params (`crates/vnoc/src/protocol.rs`, `AttachParams`). `format` is left out for a note: an older core knows only notes. */
interface AttachParams {
  key: string;
  title: string;
  markers?: boolean;
  document?: { uri: string; version: number; text: string };
  format?: DocFormat;
}

interface AttachResult {
  id: string;
  doc: string;
  id_in_code: boolean;
  notice: string | null;
}

/**
 * The title box: VS Code's own input box, with one button that switches between a Markdown note (the default every time) and an HTML page. Resolves to the
 * title without its ending and the kind (the ending decides when the title has one, the button when it has not: `resolveTitle`), or `undefined` when the box is dismissed (Esc): nothing has been written.
 */
function askTitle(name: string, value: string): Promise<{ title: string; kind: DocFormat } | undefined> {
  return new Promise((resolve) => {
    const box = vscode.window.createInputBox();
    let button: DocFormat = "md";
    // the kind the box shows: what the title's ending says, else the button's
    const kindNow = () => resolveTitle(box.value, button).kind;
    let shown: DocFormat | undefined;
    const show = () => {
      const now = kindNow();
      if (now === shown) return; // the box already says it: typing does not redraw the button
      shown = now;
      const words = addDocBox(now, name);
      box.title = words.title;
      box.prompt = words.prompt;
      box.buttons = [{ iconPath: new vscode.ThemeIcon(words.icon), tooltip: words.tooltip }];
    };
    show();
    box.value = value;
    box.ignoreFocusOut = true;
    let answered = false;
    const finish = (answer: { title: string; kind: DocFormat } | undefined) => {
      if (answered) return;
      answered = true;
      resolve(answer);
      box.dispose();
    };
    box.onDidTriggerButton(() => {
      button = otherKind(button);
      show();
    });
    box.onDidChangeValue((text) => {
      box.validationMessage = resolveTitle(text, button).title ? undefined : NEEDS_A_TITLE;
      show();
    });
    box.onDidAccept(() => {
      const { title, kind } = resolveTitle(box.value, button);
      if (!title) {
        box.validationMessage = NEEDS_A_TITLE;
        return;
      }
      finish({ title, kind });
    });
    box.onDidHide(() => finish(undefined));
    box.show();
  });
}

/** What the first-attach question says V-NOC will write, by kind of node. */
const MARKER: Record<TreeNode["kind"], string> = {
  function: "an ID line in {name}'s code",
  class: "an ID line in {name}'s code",
  file: "a `# FileID:` comment at the top of {name}",
  folder: "a .vnoc-id file to the folder {name}",
};

/**
 * `node` is a node of `vnoc/structure`: its `id` is `path::qualname` (or `#n`) for a function or class, the path from the git root for a
 * file or folder. `existingDocs` is how many docs the node has: the first one is pre-filled with "Overview", later ones start empty.
 * Resolves to whether a doc was added. Failures are shown to the user here; the promise only rejects for bugs.
 */
export async function addDoc(request: Request, gitRoot: string, node: TreeNode, existingDocs: number): Promise<boolean> {
  try {
    const key = node.id;
    const file = key.split("::")[0];
    // the node's own name, from the core's outline; the key's last dot only when the node has none
    const name = nodeName(key, node.name);

    const asked = await askTitle(name, existingDocs === 0 ? "Overview" : "");
    if (asked === undefined) return false; // Esc: nothing has been written
    const { title, kind } = asked;

    // the one time V-NOC edits the user's code without being asked in so many words
    let markers: boolean | undefined;
    if (!(await request<ProjectInfo>("vnoc/projectInfo")).initialized) {
      const answer = await vscode.window.showInformationMessage(
        `V-NOC will add ${MARKER[node.kind].replace("{name}", name)} and create a .vnoc/ folder in this repository.`,
        { modal: true },
        "Add doc",
        "Add without ID",
      );
      if (!answer) return false;
      markers = answer === "Add doc";
    }

    // a folder has no document: the core writes its `.vnoc-id` itself
    const document = node.kind === "folder" ? undefined : await vscode.workspace.openTextDocument(vscode.Uri.file(path.join(gitRoot, file)));
    const wasDirty = document?.isDirty ?? false;
    const params: AttachParams = {
      key,
      title,
      // sent for a page only: a note is what an older core does, and it gets exactly what it always got
      ...(kind === "html" ? { format: "html" as const } : {}),
      markers,
      document: document && { uri: document.uri.toString(), version: document.version, text: document.getText() },
    };
    const result = await request<AttachResult>("vnoc/attach", params);

    // The ID is in the editor's buffer now. Save it so the core's index sees it, unless the user had unsaved work of their own.
    if (result.id_in_code && !wasDirty) await document?.save();
    if (result.notice) void vscode.window.showWarningMessage(`V-NOC: ${result.notice}`);

    const doc = await vscode.window.showTextDocument(vscode.Uri.file(result.doc));
    const start = new vscode.Position(Math.min(startLine(kind, doc.document.getText()), doc.document.lineCount - 1), 0);
    doc.selection = new vscode.Selection(start, start);
    return true;
  } catch (e) {
    void vscode.window.showErrorMessage(`V-NOC: ${(e as Error).message ?? e}`);
    return false;
  }
}
