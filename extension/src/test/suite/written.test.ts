import * as assert from "assert";
import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";

import { dedent } from "@vnoc/shared/indent";
import type { CodeResult, EditSaveParams, EditSaveResult, Range, TreeNode } from "@vnoc/shared/messages";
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
  editSave(params: EditSaveParams): Promise<EditSaveResult>;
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

// Save on a draft whose file is not there any more (docs/17 §7). VS Code may still hold the document of a deleted file, and a save of that would make the file again.
suite("a draft whose file is not there (docs/17-edit-in-canvas.md §7)", () => {
  const BODY = "def f():\n    return 1\n";
  const range = { start: { line: 0, character: 0 }, end: { line: 1, character: 12 } };
  let folder: string;
  const made: string[] = [];

  suiteSetup(async () => {
    api = guarded(await vscode.extensions.getExtension("vnoc.vnoc")!.activate());
    folder = vscode.workspace.workspaceFolders![0].uri.fsPath;
  });

  suiteTeardown(() => {
    for (const file of made) {
      if (!fs.existsSync(file)) continue;
      fs.chmodSync(file, 0o644);
      fs.unlinkSync(file);
    }
  });

  const write = (name: string) => {
    const file = path.join(folder, name);
    fs.writeFileSync(file, BODY);
    made.push(file);
    return file;
  };
  const draft = (name: string, version: number) => ({ key: `${name}::f`, path: name, range, version, base: BODY.trimEnd(), prefix: "", eol: "\n" as const, text: "def f():\n    return 2" });

  test("deleted, though VS Code holds its document: gone, and the file is not made again", async () => {
    const file = write("gone_deleted.py");
    const got = await api.codeOf("gone_deleted.py", range);
    fs.unlinkSync(file);
    assert.deepStrictEqual(await api.editSave(draft("gone_deleted.py", got.version)), { gone: true });
    assert.ok(!fs.existsSync(file));
  });

  test("renamed: gone, and neither name is written", async () => {
    const file = write("gone_renamed.py");
    const got = await api.codeOf("gone_renamed.py", range);
    const to = path.join(folder, "gone_renamed_to.py");
    made.push(to);
    fs.renameSync(file, to);
    assert.deepStrictEqual(await api.editSave(draft("gone_renamed.py", got.version)), { gone: true });
    assert.deepStrictEqual([fs.existsSync(file), fs.readFileSync(to, "utf8")], [false, BODY]);
  });

  test("not readable: an error, not gone, and nothing is written", async function () {
    if (process.platform === "win32") this.skip();
    const file = write("gone_unreadable.py"); // never opened: VS Code has no copy of it
    fs.chmodSync(file, 0o000);
    try {
      await assert.rejects(api.editSave(draft("gone_unreadable.py", 1)));
    } finally {
      fs.chmodSync(file, 0o644);
    }
    assert.strictEqual(fs.readFileSync(file, "utf8"), BODY);
  });
});
