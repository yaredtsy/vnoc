import * as assert from "assert";
import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";

import { dedent } from "@vnoc/shared/indent";
import type { CodeResult, Range, TreeNode } from "@vnoc/shared/messages";
import { allNodes } from "@vnoc/shared/tree";
import { canvasTabs, closeCanvas, guarded, sleep, soft, until } from "./util";

// A card reads a written file again (docs/38-standalone/). The write keeps every line and column where it was, so the index says nothing of it, and the file is in
// no tab, so no dot appears: the file watcher's word is all the card has. Also how long a card whose draft was saved takes to be writable again.

interface Api {
  structure(): Promise<{ root: TreeNode; git_root: string }>;
  codeShown(): { key: string; dirty: boolean; text: string }[];
  dirtyFiles(): string[];
  editStates(): { key: string; state: string }[];
  viewCommand(data: { name: "setDraft" | "save"; key: string; text?: string }): void;
  setDraftNotify(notify?: (message: string, ...buttons: string[]) => Promise<string | undefined>): void;
  codeOf(path: string, range: Range): Promise<CodeResult>;
  dispatch(intent: { type: "expand"; ids: string[] } | { type: "reveal"; id: string; canvas: boolean } | { type: "collapseAll" }): void;
}

const suiteSetup = (fn: (this: Mocha.Context) => unknown) => globalThis.suiteSetup(soft(fn));
let api: Api;

const KEY = "nested.py::decorated";

suite("a written file (docs/38-standalone/)", () => {
  let file: string;
  let original: string;
  let node: TreeNode;

  suiteSetup(async () => {
    api = guarded(await vscode.extensions.getExtension("vnoc.vnoc")!.activate());
    api.setDraftNotify(async () => "Discard");
    file = path.join(vscode.workspace.workspaceFolders![0].uri.fsPath, "nested.py");
    original = fs.readFileSync(file, "utf8");
  });

  const states = (since: number) => api.editStates().slice(since).filter((p) => p.key === KEY).map((p) => p.state);
  const drawn = (since: number) => api.codeShown().slice(since).filter((p) => p.key === KEY).at(-1)?.text;

  /** The card of `decorated` with its code drawn, as *Edit in Card* does it. */
  async function card(): Promise<void> {
    node = allNodes((await api.structure()).root).find((n) => n.id === KEY)!;
    await vscode.commands.executeCommand("vnoc.openCanvas");
    await until("the canvas tab", () => canvasTabs().length === 1);
    api.dispatch({ type: "expand", ids: ["nested.py"] });
    const since = api.editStates().length;
    for (let waited = 0; states(since).at(-1) !== "reading"; waited += 500) {
      assert.ok(waited < 30_000, `the card never showed its code (${states(since).join(" ")})`);
      api.dispatch({ type: "reveal", id: node.id, canvas: true });
      await vscode.commands.executeCommand("vnoc.editInCard", node);
      await sleep(500);
    }
  }

  /** The file as it was, also in the document VS Code may hold of it. */
  async function restore(): Promise<void> {
    if (fs.readFileSync(file, "utf8") !== original) fs.writeFileSync(file, original);
    await until("VS Code to have the file as it was", () => {
      const held = vscode.workspace.textDocuments.find((d) => d.uri.fsPath === file);
      return held === undefined || held.getText() === original;
    });
  }

  teardown(async () => {
    await closeCanvas();
    api.dispatch({ type: "collapseAll" });
    await restore();
  });

  test("written on disk, in no tab, with every line where it was: the card shows the new code", async () => {
    await card();
    const since = api.codeShown().length;
    const range = JSON.stringify(node.range);
    fs.writeFileSync(file, original.replace("return 9", "return 7"));
    await until("the card to draw the new code", () => drawn(since)?.includes("return 7") === true);
    assert.deepStrictEqual(api.dirtyFiles(), []);
    assert.strictEqual(JSON.stringify(allNodes((await api.structure()).root).find((n) => n.id === KEY)!.range), range, "the index had nothing to say");
  });

  test("a draft that keeps every line where it was is saved, and the card takes typing again at once", async () => {
    await card();
    const got = await api.codeOf("nested.py", node.range!);
    const start = dedent(got.text, got.prefix);
    const since = api.editStates().length;
    for (let waited = 0; states(since).at(-1) !== "editing"; waited += 250) {
      assert.ok(waited < 15_000, "typing never started a draft");
      api.viewCommand({ name: "setDraft", key: KEY, text: start.replace("return 9", "return 6") });
      await sleep(250);
    }
    const saving = api.editStates().length;
    const asked = Date.now();
    api.viewCommand({ name: "save", key: KEY });
    while (states(saving).at(-1) !== "reading") {
      assert.ok(Date.now() - asked < 10_000, `the save did not end (${states(saving).join(" ")})`);
      await sleep(20);
    }
    const ms = Date.now() - asked;
    console.log(`      save to writable: ${ms} ms`);
    assert.ok(fs.readFileSync(file, "utf8").includes("return 6"));
    assert.ok(ms < 2500, `${ms} ms: the card waited for an index that had nothing to say`);
  });
});
