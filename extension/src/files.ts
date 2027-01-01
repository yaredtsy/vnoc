import * as path from "path";
import * as vscode from "vscode";

import type { Range } from "@vnoc/shared/messages";
import type { Doc } from "@vnoc/host/editor.ts";

// Where a node is on disk, which the Explorer's menu needs, and VS Code's documents and ranges as the host has them.

/** The file or folder of a path below the opened folder. */
export function absolute(relative: string): vscode.Uri {
  const folder = vscode.workspace.workspaceFolders?.[0];
  return vscode.Uri.file(folder ? path.join(folder.uri.fsPath, relative) : relative);
}

export const vsRange = (r: Range): vscode.Range => new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character);

/** VS Code's document as the host reads it. */
export function docOf(document: vscode.TextDocument): Doc {
  return {
    get uri() {
      return document.uri.toString();
    },
    get version() {
      return document.version;
    },
    get dirty() {
      return document.isDirty;
    },
    get eol() {
      return document.eol === vscode.EndOfLine.CRLF ? ("\r\n" as const) : ("\n" as const);
    },
    text: (range) => document.getText(range && vsRange(range)),
    line: (n) => document.lineAt(Math.min(n, document.lineCount - 1)).text,
    // an edit of the buffer: it carries no version, so the caller's check is the only one
    replace: async (range, text) => {
      const edit = new vscode.WorkspaceEdit();
      edit.replace(document.uri, vsRange(range), text);
      return vscode.workspace.applyEdit(edit);
    },
    save: async () => document.save(),
  };
}
