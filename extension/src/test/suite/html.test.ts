import * as assert from "assert";
import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";

import type { EditStartParams, EditStartResult, TreeNode } from "@vnoc/shared/messages";
import { allNodes } from "@vnoc/shared/tree";
import { closeCanvas, guarded, sleep, soft, until, waitFor } from "./util";

// HTML docs (docs/36-html-docs.md, step H4): a node's doc can be a page. The docs tab shows it in its sandboxed frame (the viewer's runtime inside the frame tells the panel `ready`, and the panel tells the host:
// that is what the suite waits for, as it waits for `editState`), the pencil shows its source as html, Save writes the file and the page loads again, a Markdown doc beside it is still Markdown. The suite
// cannot see into a webview: what the frame holds (what ran, what was refused) is the probe's (`spikes/html-doc-frame/run-product.mjs`).

interface Api {
  structure(): Promise<{ root: TreeNode; git_root: string }>;
  editStates(): { key: string; state: string; elsewhere: boolean; mark: string | null }[];
  htmlDocStates(): { key: string; state: string }[];
  docsShown(): { pinned: string | null; node: string | null; doc: string | null }[];
  viewCommand(data: { name: "docEdit" | "docSetDraft" | "docSave"; key?: string; text?: string }): void;
  request<T>(method: string, params?: object): Promise<T>;
  editStartRequest(params: EditStartParams): Promise<EditStartResult>;
  setDraftNotify(notify?: (message: string, ...buttons: string[]) => Promise<string | undefined>): void;
  showDoc(params: { node: string | null; nodeId: string; missing: boolean; path: string }): Promise<void>;
  webviewErrors(): string[];
}
// the hooks of this file wait for the core: when it has stopped answering they stand aside (`soft`), and each test fails at once (nothing is skipped)
const suiteSetup = (fn: (this: Mocha.Context) => unknown) => globalThis.suiteSetup(soft(fn));

let api: Api;

const PAGE = `<!doctype html>
<html lang="en"><head><title>Retry flow</title><style>body { background: #123456; color: #eee }</style></head>
<body><h1>Retry flow</h1><p id="word">zanzibar backoff</p>
<script>document.getElementById("word").addEventListener("click", function () { this.textContent = "clicked"; });</script>
</body></html>
`;

suite("an HTML doc in the doc panel (docs/36-html-docs.md, step H4)", () => {
  const NODE = "nested.py::decorated";
  let docs: { html: string; md: string };
  let docDir: string;
  let vnoc: string;
  let madeVnoc = false;
  let node: TreeNode;
  let pageText: string;

  suiteSetup(async function () {
    this.timeout(90_000);
    api = guarded(await vscode.extensions.getExtension("vnoc.vnoc")!.activate());
    api.setDraftNotify(async () => "Discard");
    const { root, git_root } = await api.structure();
    vnoc = path.join(git_root, ".vnoc");
    madeVnoc = !fs.existsSync(vnoc);
    const file = path.join(vscode.workspace.workspaceFolders![0].uri.fsPath, "nested.py");
    const document = () => ({ uri: vscode.Uri.file(file).toString(), version: 1, text: fs.readFileSync(file, "utf8") });
    // a page and a note on the function, through the core as Add doc makes them (no marker: nothing is written into the code). The page's file name sorts first, so the docs tab shows it
    const made = await api.request<{ id: string }>("vnoc/attach", { key: NODE, title: "A flow page", markers: false, format: "html", document: document() });
    await api.request("vnoc/attach", { key: NODE, title: "B flow note", markers: false, document: document() });
    const listed = await api.request<{ path: string; format?: string }[]>("vnoc/docs", { id: made.id });
    docs = { html: listed.find((d) => d.format === "html")!.path, md: listed.find((d) => d.format !== "html")!.path };
    docDir = path.dirname(docs.html);
    // a small page of our own in the file, under the frontmatter the core wrote
    const written = fs.readFileSync(docs.html, "utf8");
    pageText = written.slice(0, written.indexOf("\n---\n") + 5) + PAGE;
    fs.writeFileSync(docs.html, pageText);
    await waitFor("the two docs on the function", async () => allNodes((await api.structure()).root).find((n) => n.id === NODE)?.docs === 2, 30_000);
    node = allNodes((await api.structure()).root).find((n) => n.id === NODE)!;
  });

  suiteTeardown(async () => {
    api.setDraftNotify(async () => "Discard");
    await closeCanvas();
    await vscode.window.tabGroups.close(docsTabs());
    fs.rmSync(madeVnoc ? vnoc : docDir, { recursive: true, force: true });
  });

  const docsTabs = () => vscode.window.tabGroups.all.flatMap((g) => g.tabs).filter((t) => t.input instanceof vscode.TabInputWebview && t.input.viewType.endsWith("vnoc.docs"));
  const readies = (key: string) => api.htmlDocStates().filter((p) => p.key === key && p.state === "ready").length;
  const stateOf = (since: number) => api.editStates().slice(since).filter((p) => p.key === docs.html).at(-1);
  const edited = (text: string) => text.replace("<h1>Retry flow</h1>", "<h1>Retry flow, edited</h1>");
  async function closeDocsTab() {
    await vscode.window.tabGroups.close(docsTabs());
    await until("the docs tab to close", () => docsTabs().length === 0);
  }

  test("the doc list has both kinds, the page's file is listed under its own title, and the docs tab shows the page: its frame loads and its runtime says ready", async () => {
    const listed = await api.request<{ path: string; title: string; format?: string }[]>("vnoc/docs", { id: allNodes((await api.structure()).root).find((n) => n.id === NODE)!.node_id! });
    assert.deepStrictEqual(
      listed.map((d) => [path.basename(d.path), d.format, d.title]),
      [
        [path.basename(docs.html), "html", "Retry flow"],
        [path.basename(docs.md), "md", "B flow note"],
      ],
      "the picker is fed this: both kinds, the page under its <title>",
    );
    const before = readies(docs.html);
    try {
      await vscode.commands.executeCommand("vnoc.showDocs", node);
      await until("the docs tab", () => docsTabs().length === 1);
      await until("the docs tab to show the page", () => api.docsShown().some((d) => d.doc === docs.html), 30_000);
      await waitFor("the page to load in its frame and say ready", () => readies(docs.html) > before, 30_000);
      assert.deepStrictEqual(api.webviewErrors(), []);
    } finally {
      await closeDocsTab();
    }
  });

  test("Edit shows the source, typing starts a draft, Save writes the file and the page loads again with the new text", async () => {
    const since = api.editStates().length;
    try {
      await vscode.commands.executeCommand("vnoc.showDocs", node);
      await until("the docs tab", () => docsTabs().length === 1);
      await waitFor("the page to be shown", () => readies(docs.html) > 0, 30_000);
      // the pencil, then typing, until the panel says `editing`: an event sent before the page listens is lost, so both are sent until it does
      for (let waited = 0; stateOf(since)?.state !== "editing"; waited += 500) {
        assert.ok(waited < 30_000, `the panel never said editing (last: ${JSON.stringify(stateOf(since))})`);
        api.viewCommand({ name: "docEdit", key: docs.html });
        api.viewCommand({ name: "docSetDraft", key: docs.html, text: edited(pageText) });
        await sleep(500);
      }
      assert.strictEqual(fs.readFileSync(docs.html, "utf8"), pageText, "nothing is written until Save");
      const loadedBefore = readies(docs.html);
      api.viewCommand({ name: "docSave", key: docs.html });
      await waitFor("the file on disk to be the edited text, byte for byte", () => fs.readFileSync(docs.html, "utf8") === edited(pageText), 30_000);
      await waitFor("the panel to be reading again", () => stateOf(since)?.state === "reading", 10_000);
      await waitFor("the page to load again, with the new text", () => readies(docs.html) > loadedBefore, 30_000);
      assert.deepStrictEqual(api.webviewErrors(), []);
    } finally {
      await closeDocsTab();
      fs.writeFileSync(docs.html, pageText);
    }
  });

  test("a Markdown doc on the same node is still drawn as Markdown: no frame, and the page's state does not move", async () => {
    try {
      const from = api.docsShown().length;
      const since = api.editStates().length;
      await vscode.commands.executeCommand("vnoc.showDocs", node);
      await until("the docs tab", () => docsTabs().length === 1);
      await until("the new docs tab to show the page first", () => api.docsShown().slice(from).some((d) => d.doc === docs.html), 30_000);
      // the pick is sent until the tab shows the note: a message sent before a new page listens is lost
      for (let waited = 0; api.docsShown().at(-1)?.doc !== docs.md; waited += 1000) {
        assert.ok(waited < 30_000, `the docs tab never showed the note (last: ${JSON.stringify(api.docsShown().at(-1))})`);
        await api.showDoc({ node: NODE, nodeId: node.node_id!, missing: false, path: docs.md });
        await sleep(1000);
      }
      const framed = api.htmlDocStates().length;
      await waitFor("the panel to be reading the note", () => api.editStates().slice(since).some((p) => p.key === docs.md && p.state === "reading"), 30_000);
      await sleep(1500);
      assert.strictEqual(api.htmlDocStates().length, framed, "a note makes no frame");
      assert.ok(!api.htmlDocStates().some((p) => p.key === docs.md), "no frame ever carried the note's path");
      assert.deepStrictEqual(api.webviewErrors(), []);
    } finally {
      await closeDocsTab();
    }
  });

  test("the host takes a .html doc under .vnoc/nodes/ and refuses any other path, .html or not", async () => {
    const root = (await api.structure()).git_root;
    const ok = await api.editStartRequest({ kind: "doc", path: docs.html, page: "docs" });
    assert.ok("text" in ok, "the page of a node is a doc");
    for (const outside of [path.join(root, "nested.py"), path.join(root, "outside.html"), path.join(root, ".vnoc", "outside.html"), path.join(docDir, "..", "..", "..", "..", "outside.html"), path.join(docDir, "page.html.bak"), path.join(docDir, "page.htm")]) {
      await assert.rejects(api.editStartRequest({ kind: "doc", path: outside, page: "docs" }), /is not a V-NOC doc/, outside);
    }
  });
});
