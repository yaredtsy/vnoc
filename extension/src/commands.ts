import * as path from "path";
import * as vscode from "vscode";

import type { EditDiffParams, EditSaveParams, EditSaveResult, EditStartResult, Range } from "@vnoc/shared/messages";
import { findNode } from "@vnoc/shared/tree";
import { reindent } from "@vnoc/shared/indent";
import type { DraftDocs } from "./draftDocs";
import { dropsId } from "@vnoc/shared/idLine";
import { SAVE_ANYWAY, afterLocate, answerForAlready, docLocate, firstStep, idQuestion, outcomeAfterApply, wholeRange, withDraft } from "@vnoc/host/saveDraft.ts";
import type { Docs } from "@vnoc/host/docs.ts";
import { fileIn } from "@vnoc/host/commands/inFolder.ts";
import type { Core } from "@vnoc/host/core.ts";
import type { Dialogs } from "@vnoc/host/editor.ts";
import { MENU_NAMES } from "@vnoc/host/menu.ts";
import { saying } from "@vnoc/host/saying.ts";
import type { SessionStore } from "@vnoc/host/session.ts";
import type { VnocWindow } from "@vnoc/host/window.ts";
import { Arguments } from "./arguments";
import type { Surfaces } from "./surfaces";
import type { CliSetup } from "./cliSetup";
import { emptyTrash } from "./trash";
import { absolute } from "./files";

// The `vnoc.*` commands. Those a menu shares with the browser are the window's table (`host/menu.ts`), registered here with VS Code's argument turned into a page's (`arguments.ts`); the rest
// need VS Code. And what Save, Edit and Show Diff on a card do. The commands never keep state of their own.

/** Where the function of a draft is in a document's text now, or null: the core's `vnoc/locate`. A parameter of Save so that a test can pass its own. */
export type Locate = (key: string, document: { uri: string; version: number; text: string }) => Promise<Range | null>;

/** Asks whether a draft that takes its function's `ID:` away may be saved (§7): the draft's key; true is Save Anyway. A parameter of Save so that a test can answer. */
export type AskToDropId = (key: string) => Promise<boolean>;

export class Commands {
  private readonly args: Arguments;

  constructor(
    private readonly core: Core,
    private readonly store: SessionStore,
    private readonly panels: Surfaces,
    /** the in-memory documents "Show Diff" puts beside the file */
    private readonly draftDocs: DraftDocs,
    /** a doc's path is checked here (§8): inside `<git root>/.vnoc/nodes/`, a `.md` or a `.html` */
    private readonly docs: Docs,
    /** the command in PATH, the coding agents, and the offer made after a first attach (07 §3) */
    private readonly cli: CliSetup,
    /** shows the V-NOC output channel */
    private readonly showLog: () => void,
    /** what a page asks for too: the window's (`host/commands/`) */
    private readonly shared: VnocWindow["commands"],
    private readonly menu: VnocWindow["menu"],
    /** where what goes wrong is said */
    private readonly dialogs: Pick<Dialogs, "say">,
  ) {
    this.args = new Arguments(core, store);
  }

  /** Registers every command, and the cursor follower. */
  register(): vscode.Disposable[] {
    const on = (name: string, run: (arg: unknown, selected?: unknown) => unknown) => vscode.commands.registerCommand(name, saying(this.dialogs, run));
    return [
      // what the menus of the pages and of Needs Attention do: the window's table
      ...MENU_NAMES.map((name) =>
        on(name, async (arg, selected) => {
          const { argument, how } = await this.args.of(name, arg, selected);
          const done = await this.menu[name](argument, how);
          // an unpinned docs tab shows the cursor node: make sure the session has it, also when no cursor has moved since the window opened
          if (name === "vnoc.showDocs") this.args.syncCursor();
          return done;
        }),
      ),
      // Open Canvas takes no node: it brings the canvas up as it was (the title button, the palette). With a node it is Open in Canvas
      on("vnoc.openCanvas", () => void this.panels.showCanvas()),
      on("vnoc.focusJump", (depth) => this.store.dispatch({ type: "focusJump", depth: Number(depth) })),
      on("vnoc.showLog", () => this.showLog()),
      on("vnoc.revealInExplorer", async (arg, selected) => {
        await vscode.commands.executeCommand("revealInExplorer", absolute((await this.args.nodeFor(arg, selected)).path));
      }),
      on("vnoc.openTour", (arg) => this.shared.openTour(arg)),
      on("vnoc.emptyTrash", () => emptyTrash(this.core, this.core.missing.length)),
      // the command line (07 §3): the palette only. Each answers what it did, for the window suite; `setUpAgents` takes `{ agents, confirm: true }` to skip its two questions
      on("vnoc.installCli", () => this.cli.installCli()),
      on("vnoc.uninstallCli", () => this.cli.uninstallCli()),
      on("vnoc.setUpAgents", (arg) => this.cli.setUpAgents(arg)),
      this.args.followCursor(),
    ];
  }

  syncCursor(): void {
    this.args.syncCursor();
  }

  /**
   * Edit on a doc (§8): the same answer as for a function, with the whole file as the range and no prefix. A doc with unsaved changes in a tab is refused (E5), or saved first.
   * There is no range to refresh after the save, so "Save and Edit" answers the draft's start at once. The path is the doc file's own (`DocInfo.path`), checked by `Docs`.
   */
  async editStartDocOf(file: string, saveFirst: boolean): Promise<EditStartResult> {
    const doc = await vscode.workspace.openTextDocument(vscode.Uri.file(this.docs.resolve(file)));
    if (doc.isDirty) {
      if (!saveFirst) return { dirty: true };
      if (!(await doc.save())) throw new Error(`${path.basename(file)} could not be saved.`);
    }
    const text = doc.getText();
    return { text, version: doc.version, prefix: "", eol: doc.eol === vscode.EndOfLine.CRLF ? "\r\n" : "\n", range: wholeRange(text) };
  }

  /**
   * The document a draft is of: a function's file below the opened folder, or, for a doc (§8), the doc's file. A doc that cannot be opened (deleted or renamed since the draft
   * started) is `null`: the function is gone, as for a function the core cannot find (§7). A path that is not a V-NOC doc is an error, not "gone".
   */
  private async draftDocument(p: { kind?: "doc"; path: string }): Promise<vscode.TextDocument | null> {
    if (p.kind !== "doc") return vscode.workspace.openTextDocument(vscode.Uri.file(fileIn(vscode.workspace.workspaceFolders?.[0]?.uri.fsPath, p.path)));
    const file = this.docs.resolve(p.path);
    return vscode.workspace.openTextDocument(vscode.Uri.file(file)).then(
      (doc) => doc,
      () => null,
    );
  }

  /**
   * Save on a draft (docs/17-edit-in-canvas.md §6, E4). `applyEdit` carries no version and applies at any range, so the check is here, in three steps whose rules are
   * `saveDraft.ts`. The version and the text under the range against the draft's; if the version moved on, the core says where the function is now (`locate`, a
   * parameter so a test can pass one that edits the document before it answers) and the version is read again after it answers. **No `await` between the last
   * read and the call to `applyEdit`**: any await lets the document move on, and nothing after it would notice. A draft that was written already answers `saved`,
   * and writes nothing. The file is saved only if it was not dirty before: unsaved work of the user's own in a tab is never saved for them.
   *
   * §7: a draft that takes the function's `ID:` away asks first (`ask`, a parameter so a test can answer), in the row that writes and in no other. The question is the one
   * await before the write, so the document may have changed while it was open: after Save Anyway the rows run again from the top, reading the version again, and the
   * second pass does not ask again. Cancel answers `{ cancelled: true }` and writes nothing.
   */
  async editSaveOf(p: EditSaveParams, locate?: Locate, ask: AskToDropId = (key) => this.askToDropId(key)): Promise<EditSaveResult> {
    const doc = await this.draftDocument(p);
    if (doc === null) return { gone: true }; // §8: the doc's file was deleted or renamed
    // §8: a doc is all of one file, so the core has nothing to look for (the whole document is where it is), and a doc has no ID line to take away
    const where: Locate = locate ?? (p.kind === "doc" ? docLocate : (key, document) => this.locateInCore(key, document));
    const written = reindent(p.text, p.base, p.prefix, p.eol);
    const vsRange = (r: Range) => new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character);
    const takesId = p.kind !== "doc" && dropsId(p.base, written);
    for (let asked = false; ; asked = true) {
      // from here to the first `await` (the core's answer, or the question) or to `applyEdit`: synchronous
      let at = p.range;
      const step = firstStep({ draftVersion: p.version, version: doc.version, current: doc.getText(vsRange(p.range)), base: p.base, written });
      let row: "write" | "already" | "conflict" | "gone";
      if (step !== "locate") row = step;
      else {
        const sent = doc.version;
        const found = await where(p.key, { uri: doc.uri.toString(), version: sent, text: doc.getText() });
        if (found) at = found;
        row = afterLocate({ found: found !== null, sentVersion: sent, version: doc.version, current: found ? doc.getText(vsRange(found)) : "", base: p.base, written });
      }
      if (row === "gone") return { gone: true };
      if (row === "conflict") return { conflict: true };
      if (row === "already") return answerForAlready(doc.isDirty) === "saved" ? { saved: true } : { written: true };
      if (takesId && !asked) {
        if (!(await ask(p.key))) return { cancelled: true };
        continue; // the document may have moved while the question was open: choose the row again
      }
      const wasDirty = doc.isDirty;
      const edit = new vscode.WorkspaceEdit();
      edit.replace(doc.uri, vsRange(at), written);
      const applied = await vscode.workspace.applyEdit(edit);
      const saved = applied && !wasDirty && (await doc.save());
      const outcome = outcomeAfterApply(applied, saved);
      return outcome === "conflict" ? { conflict: true } : outcome === "saved" ? { saved: true } : { written: true };
    }
  }

  /** The modal of §7: Save Anyway, or Cancel (VS Code adds it). Dismissing it is Cancel. */
  private async askToDropId(key: string): Promise<boolean> {
    const node = this.core.tree ? findNode(this.core.tree, key) : undefined;
    return (await vscode.window.showWarningMessage(idQuestion(key, node?.name), { modal: true }, SAVE_ANYWAY)) === SAVE_ANYWAY;
  }

  /** Where the core finds the function in this text, or null. */
  private async locateInCore(key: string, document: { uri: string; version: number; text: string }): Promise<Range | null> {
    const found = await this.core.request<{ range: Range } | null>("vnoc/locate", { key, document });
    return found?.range ?? null;
  }

  /**
   * Show Diff on a conflict: the file on the right, on the left the file with the draft in the function's place (where the core finds it now, else where the draft
   * started), in VS Code's diff editor. The left is a document in memory (`vnoc-draft:`): nothing is written.
   */
  async editDiffOf(p: EditDiffParams): Promise<void> {
    const doc = await this.draftDocument(p);
    if (doc === null) throw new Error(`${path.basename(p.path)} is not there any more.`);
    const found = p.kind === "doc" ? wholeRange(doc.getText()) : await this.locateInCore(p.key, { uri: doc.uri.toString(), version: doc.version, text: doc.getText() }).catch(() => null);
    const range = found ?? p.range;
    const from = doc.offsetAt(new vscode.Position(range.start.line, range.start.character));
    const to = doc.offsetAt(new vscode.Position(range.end.line, range.end.character));
    const left = this.draftDocs.add(doc.uri, withDraft(doc.getText(), from, to, reindent(p.text, p.base, p.prefix, p.eol)));
    const name = p.kind === "doc" ? path.basename(p.path) : p.key.slice(p.key.indexOf("::") + 2);
    await vscode.commands.executeCommand("vscode.diff", left, doc.uri, `${name}: your draft ↔ ${path.basename(p.path)}`);
  }
}
