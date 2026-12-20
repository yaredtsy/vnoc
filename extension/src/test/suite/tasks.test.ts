import * as assert from "assert";
import { spawnSync } from "child_process";
import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";

import type { Notes, StructureResult } from "@vnoc/shared/messages";
import type { TasksTree } from "@vnoc/shared/tasks.ts";
import { approveTop, canvasTabs, guarded, soft, until } from "./util";

// The TASKS tree and one task's panel in a real window, on Miniblog (docs/29-tasks/build/05 TK22, TK23; `runTest.ts` gives this suite a window of its own, a copy of `crates/vnoc/tests/fixtures/miniblog` made a git repository). The plan
// is made by the built `vnoc task plan` on the fixture's `miniblog-plan/`, in another process, as a terminal would. The suite cannot see the pages, so it reads what the section and the panel post
// (`tasksDrawn`, `taskDrawn`) and presses through the host (`tasksClick`: it cannot click in a webview).

type Drawn = Extract<Notes, { type: "tasksDrawn" }>;
type PanelDrawn = Extract<Notes, { type: "taskDrawn" }>;
interface Api {
  structure(): Promise<StructureResult>;
  tasksDrawn(): Drawn[];
  taskDrawn(): PanelDrawn[];
  session(): unknown;
  tasksClick(what: string): void;
  taskSelected(): string | null;
  sidebarOpen(): boolean;
  webviewErrors(): string[];
  cli: { binaryPath(): string | undefined; driverPaths(): string[] };
  request<T>(method: string, params?: object): Promise<T>;
}
let api: Api;

// the hooks of this file wait for the core: when it has stopped answering they stand aside (`soft`), and each test fails at once
const suiteSetup = (fn: (this: Mocha.Context) => unknown) => globalThis.suiteSetup(soft(fn));

const workspace = () => vscode.workspace.workspaceFolders![0].uri.fsPath;
/** The fixture's plan files: `crates/vnoc/tests/fixtures/miniblog-plan/` of this repository (the extension is its `extension/` folder). */
const planFile = (name: string) => fs.readFileSync(path.join(vscode.extensions.getExtension("vnoc.vnoc")!.extensionPath, "..", "crates/vnoc/tests/fixtures/miniblog-plan", name), "utf8");

/** `vnoc task <args>` in the workspace, as a terminal runs it: the built binary and the Python driver the window's core reads the code with. `agent`: the command is an agent's (a session of Claude Code), not yours. */
function vnoc(args: string[], input = "", agent = false): string {
  const driver = api.cli.driverPaths().find((p) => p.includes("python"));
  const as = agent ? [] : ["--as", "you"];
  // yours is not an agent's, whatever runs the suite: the variables an agent's session has are the command's own
  const env: NodeJS.ProcessEnv = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
  for (const name of ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "AI_AGENT", "VNOC_AGENT"]) delete env[name];
  if (agent) Object.assign(env, { CLAUDECODE: "1", CLAUDE_CODE_SESSION_ID: "the-suite" });
  const run = spawnSync(api.cli.binaryPath()!, ["--driver", driver!, "task", ...args, ...as], { cwd: workspace(), encoding: "utf8", input, timeout: 60_000, env });
  assert.strictEqual(run.status, 0, `vnoc task ${args.join(" ")}: ${run.stderr}${run.stdout}`);
  return run.stdout;
}

/** Plans one file of the fixture under the project's top task (`TOP` in the file is its id; the top itself has none). Gives the id of the first task it made. */
function plan(file: string, top?: string, agent = false): string {
  const body = planFile(`${file}.toml`).replaceAll('"TOP"', `"${top ?? ""}"`);
  return JSON.parse(vnoc(["plan", "--file", "-", "--json"], body, agent)).answer.tasks[0].id;
}

const last = (): Drawn | undefined => api.tasksDrawn().at(-1);
const lines = (d: Drawn | undefined, depth: number): string[] => (d?.rows ?? []).filter((r) => r.depth === depth).map((r) => r.line);
/** The rows of the core's tree, for a task's id by its line. */
const tree = () => api.request<TasksTree>("vnoc/tasks");
const idOf = async (line: string): Promise<string> => {
  const row = (await tree()).rows.find((r) => r.line === line);
  assert.ok(row, `the core has no row ${line}`);
  return row.id;
};

suiteSetup(async function () {
  this.timeout(120_000);
  api = guarded(await vscode.extensions.getExtension("vnoc.vnoc")!.activate());
  // the sidebar page draws the section and says so: show it
  await vscode.commands.executeCommand("vnoc.structure.focus");
  await until("the STRUCTURE page to exist", () => api.sidebarOpen(), 30_000);
  await until("the TASKS section to draw", () => api.tasksDrawn().length > 0, 30_000);
});

suite("the TASKS tree", () => {
  let top = "";

  test("a project with no plan says so, and the section made no folder", async () => {
    await until("the empty state", () => last()?.empty?.includes("vnoc task plan") === true);
    assert.strictEqual(last()!.rows.length, 0);
    assert.strictEqual(fs.existsSync(path.join(workspace(), ".git", "vnoc")), false, "reading the tasks makes nothing");
  });

  test("a plan made in a terminal appears: the units of Miniblog, folded", async function () {
    this.timeout(120_000);
    const revision = (await api.structure()).revision;
    top = plan("miniblog");
    plan("likes", top);
    approveTop(workspace(), top);
    plan("follows", top, true); // by an agent: proposed, a plan nobody approved
    await until("the units", () => lines(last(), 0).length === 2, 30_000);
    assert.deepStrictEqual(lines(last(), 0), ["Add likes", "Follow users"]);
    assert.strictEqual(last()!.folded, false, "a plan that appears unfolds the section");
    assert.ok(last()!.rows.every((r) => r.depth === 0 && r.open === false), "every unit is folded");
    assert.deepStrictEqual(last()!.rows.map((r) => r.number), ["1", "2"]);
    assert.strictEqual(last()!.empty, null);
    assert.strictEqual((await api.structure()).revision, revision, "a plan is not the index changing");
  });

  test("unfolding likes shows 1.1 and 1.2, and unfolding 1.1 its leaves, each with its number and its line", async () => {
    api.tasksClick(`open:${await idOf("Add likes")}`);
    await until("the parts of likes", () => lines(last(), 1).length === 2);
    assert.deepStrictEqual(last()!.rows.filter((r) => r.depth === 1).map((r) => [r.number, r.line]), [["1.1", "Store likes"], ["1.2", "Show them"]]);
    api.tasksClick(`open:${await idOf("Store likes")}`);
    await until("the leaves of 1.1", () => lines(last(), 2).includes("count_likes"));
    const leaves = last()!.rows.filter((r) => r.number?.startsWith("1.1."));
    assert.deepStrictEqual(leaves.map((r) => [r.number, r.role, r.line]), [["1.1.1", "+", "Like"], ["1.1.2", "+", "save_like"], ["1.1.3", "+", "count_likes"]]);
    assert.ok(leaves.every((r) => r.count === null && r.open === null), "a leaf has no count and nothing under it");
    const likes = last()!.rows.find((r) => r.line === "Add likes")!;
    assert.strictEqual(likes.count, "0/6");
    assert.strictEqual(likes.open, true);
    // what a leaf waits for is on its right, in the core's words
    assert.strictEqual(leaves[2].right?.startsWith("needs 1."), true, `count_likes says what it waits for: ${leaves[2].right}`);
    // the part's own line is the core's (a leaf has its role and node; a parent its title and its counts)
    assert.strictEqual(last()!.rows.find((r) => r.line === "Store likes")!.count, "0/3");
  });

  test("a plan run in a terminal while the tree is open adds its unit to it", async function () {
    this.timeout(60_000);
    plan("rename", top);
    await until("the third unit", () => lines(last(), 0).length === 3, 30_000);
    assert.deepStrictEqual(lines(last(), 0), ["Add likes", "Follow users", "Rename Post.body to text"]);
    assert.strictEqual(last()!.rows.find((r) => r.line === "Add likes")!.open, true, "what was unfolded stays unfolded");
  });

  test("a drop run in a terminal takes its rows away, and its parent counts it", async function () {
    this.timeout(60_000);
    const count = (await tree()).rows.find((r) => r.line === "count_likes")!;
    vnoc(["drop", count.id, "not needed"]);
    await until("the row to go", () => !lines(last(), 2).includes("count_likes"));
    assert.strictEqual(last()!.rows.find((r) => r.line === "Store likes")!.dropped, "1 dropped");
    assert.strictEqual(last()!.rows.find((r) => r.line === "Store likes")!.count, "0/2", "the dropped is not counted");
    // a dropped unit has no parent row: the section says how many
    vnoc(["drop", await idOf("Rename Post.body to text"), "later"]);
    await until("the unit to go", () => lines(last(), 0).length === 2);
    assert.strictEqual(last()!.dropped, "1 dropped");
  });

  test("a proposed unit says so on its right, and a unit nobody has taken says nothing", async () => {
    const rows = last()!.rows;
    assert.strictEqual(rows.find((r) => r.line === "Follow users")!.right, "proposed");
    assert.strictEqual(rows.find((r) => r.line === "Follow users")!.mark, "◇");
  });

  test("a click on a row selects its task: the host holds it and the row says so", async () => {
    const save = await idOf("save_like");
    api.tasksClick(`row:${save}`);
    await until("the host to hold the task", () => api.taskSelected() === save);
    await until("the row to be selected", () => last()?.selected === save && last()!.rows.find((r) => r.id === save)?.selected === true);
    assert.deepStrictEqual(api.webviewErrors(), [], "no page showed an error");
  });
});

suite("the legend", () => {
  test("? in the head of TASKS lists the nine marks and the five roles with the core's words, and again hides them", async () => {
    assert.strictEqual(last()!.legend, null, "closed");
    api.tasksClick("legend");
    await until("the legend", () => last()?.legend !== null);
    const legend = last()!.legend!;
    assert.deepStrictEqual(legend.marks.map((m) => m.mark).join(""), "◇○⊘◐?◎✓◌✕");
    assert.deepStrictEqual(legend.roles.map((r) => r.mark).join(""), "+✎⊕−·");
    assert.ok([...legend.marks, ...legend.roles].every((l) => l.words.length > 0));
    // the same words the core sent with the tree
    const core = (await tree()).legend;
    assert.deepStrictEqual(legend, core);
    // `adds` is a write that puts something more into a node and takes nothing away (`model/01` §3)
    assert.ok(legend.roles.find((r) => r.role === "adds")!.words.includes("takes nothing away"), "the legend's word for adds");
    api.tasksClick("legend");
    await until("the legend to close", () => last()?.legend === null);
  });
});

const lastPanel = (): PanelDrawn | undefined => api.taskDrawn().at(-1);
/** The sections the panel drew, in the core's words (`docs/29-tasks/screens/02` §6): what a person reads, and never the lines the command line prints. */
const sections = () => lastPanel()!.sections!;

/** `vnoc task show <id>` as a terminal runs it: the text the agent reads. */
function show(id: string): string {
  const driver = api.cli.driverPaths().find((p) => p.includes("python"));
  const env: NodeJS.ProcessEnv = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
  const run = spawnSync(api.cli.binaryPath()!, ["--driver", driver!, "task", "show", id], { cwd: workspace(), encoding: "utf8", timeout: 60_000, env });
  assert.strictEqual(run.status, 0, run.stderr);
  return run.stdout;
}

suite("the task panel", () => {
  test("selecting 1.1.2 + save_like shows its touches, what it waits for and what waits for it", async function () {
    this.timeout(60_000);
    const save = await idOf("save_like");
    api.tasksClick(`row:${save}`);
    await until("the canvas tab", () => canvasTabs().length > 0, 30_000);
    await until("the panel of save_like", () => lastPanel()?.id === save && lastPanel()!.head?.line === "save_like", 30_000);
    const panel = lastPanel()!;
    assert.deepStrictEqual([panel.head!.number, panel.head!.role, panel.head!.state], ["1.1.2", "+", "waiting"]);
    assert.strictEqual(panel.head!.node, "blog/store/likes.py::save_like", "a leaf with no title is named by its node");
    assert.strictEqual(panel.tab, "brief");
    // touches: what it creates (a function, in its file, planned) and what it reads (a class that 1.1.1 plans)
    assert.deepStrictEqual(
      sections().touches.map((t) => [t.role, t.name, t.kind, t.file, t.place]),
      [["creates", "save_like", "function", "blog/store/likes.py", "planned"], ["reads", "Like", "class", "blog/models/like.py", "planned 1.1.1"]],
    );
    // no task creates `blog/store/likes.py`: the write says it is not there yet, and a read says nothing of the kind
    assert.deepStrictEqual(
      sections().touches.map((t) => t.implied),
      [[{ path: "blog/store/likes.py", says: "does not exist yet: create it if it is not there" }], []],
    );
    // what it waits for, each with why in a few words, as `vnoc task show` has them
    assert.deepStrictEqual(
      sections().waitsFor.map((r) => [r.number, r.line, r.reason, r.node]),
      [["1.1.1", "Like", "reads", "Like"]],
    );
    assert.ok(sections().waitedForBy.some((r) => r.number === "1.2.1" && r.reason === "reads" && r.node === "save_like"), `waited for by: ${JSON.stringify(sections().waitedForBy)}`);
    assert.strictEqual(sections().description, "keep one like, a second from the same user does nothing");
    assert.strictEqual(sections().descriptionFrom, null, "its own");
    assert.ok(!sections().documents.files.some((f) => f.from === null), "a leaf with no file of its own has none listed: its description is all it says");
    assert.strictEqual(panel.under, "Miniblog › 1 Add likes › 1.1 Store likes");
    assert.strictEqual(panel.holder, "nobody has it");
    assert.strictEqual(panel.handover, `Work on task ${save}: run \`vnoc task show ${save}\` first`);
    assert.strictEqual(panel.gone, null);
    // what only the agent needs is not drawn
    assert.deepStrictEqual(Object.keys(sections()).filter((k) => /leave|more|context/i.test(k)), []);
  });

  test("the panel is drawn as blocks, each with its name and its count, in the order of screens/02 §6", async function () {
    this.timeout(60_000);
    const save = await idOf("save_like");
    api.tasksClick(`row:${save}`);
    await until("the blocks of save_like", () => lastPanel()?.id === save && lastPanel()!.blocks.length > 0, 30_000);
    const blocks = lastPanel()!.blocks.map((b) => (b.count === null ? b.name : `${b.name} ${b.count}`));
    const s = sections();
    assert.deepStrictEqual(
      blocks,
      ["Description", `Documents ${s.documents.files.length + s.documents.links.length + s.documents.unknown.length}`, `Touches ${s.touches.length}`, `Waits for ${s.waitsFor.length}`, `Waited for by ${s.waitedForBy.length}`, "Fields"],
      "the words on the left (the documents are one block), then the rest, each part with the core's count; no rule note, no Rules block",
    );
    assert.deepStrictEqual([s.touches.length, s.waitsFor.length, s.rules.length, s.documents.files.length, s.documents.links.length], [2, 1, 0, 2, 1], "the core's counts for the panel of 1.1.2: two files marked always above it, and a path");
  });

  test("a document marked always above the task names the task it is from, and a click on its source selects that task", async function () {
    this.timeout(60_000);
    const save = await idOf("save_like");
    const likes = await idOf("Add likes");
    api.tasksClick(`row:${save}`);
    await until("the panel of save_like", () => lastPanel()?.id === save && lastPanel()!.sections !== null, 30_000);
    const files = sections().documents.files;
    assert.deepStrictEqual(files.map((f) => [f.file, f.always, f.from]), [["rules.md", true, "Miniblog"], ["rules.md", true, "Add likes"]], "the top's first, then the part's: files of any name, marked always");
    api.tasksClick("docfrom:1");
    await until("Add likes is selected", () => api.taskSelected() === likes && lastPanel()?.id === likes && lastPanel()!.head?.line === "Add likes", 30_000).catch((e) => {
      throw new Error(`${e.message}: the host holds ${api.taskSelected()}, the panel is ${lastPanel()?.id} ${lastPanel()?.head?.line}`);
    });
  });

  test("a document of more than 8 lines shows 8 and Show all; Show all shows the rest", async function () {
    this.timeout(60_000);
    const show = await idOf("Show them");
    // twelve lines of a file
    const plan = () => lastPanel()?.docsShown.find((d) => d.file === "plan.md");
    vnoc(["edit", show, "--doc", "plan.md", "--file", "-"], Array.from({ length: 12 }, (_, i) => `- step ${i + 1} of showing them`).join("\n") + "\n");
    api.tasksClick(`row:${show}`);
    await until("the cut plan", () => lastPanel()?.id === show && plan()?.showAll === true, 30_000);
    assert.deepStrictEqual(plan(), { file: "plan.md", lines: 8, showAll: true });
    assert.strictEqual(sections().documents.files.find((f) => f.file === "plan.md")?.lines, 12, "the core counted the lines of the file");
    api.tasksClick("showall:plan.md");
    await until("all of it", () => plan()?.lines === 12, 30_000);
    api.tasksClick("showall:plan.md");
    await until("cut again", () => plan()?.lines === 8, 30_000);
    // a document of eight lines or fewer has no Show all
    vnoc(["edit", show, "--doc", "plan.md", "--file", "-"], Array.from({ length: 8 }, (_, i) => `- step ${i + 1}`).join("\n") + "\n");
    await until("the short plan", () => lastPanel()?.id === show && plan()?.lines === 8 && plan()?.showAll === false, 30_000);
  });

  test("nothing in the panel is in the editor's font but addresses, commands and ids", async () => {
    const save = await idOf("save_like");
    api.tasksClick(`row:${save}`);
    await until("the panel of save_like", () => lastPanel()?.id === save && lastPanel()!.mono.length > 0);
    const s = sections();
    // what the core says is an address, a command or an id: a node's name, its file, a document's path, the check, the id, the node a rule is on
    const allowed = new Set<string>([
      ...s.touches.flatMap((t) => [t.name, ...(t.file ? [t.file] : [])]),
      ...s.waitsFor.flatMap((r) => [...(r.node ? [r.node] : []), ...(r.named ? [r.named] : [])]),
      ...s.waitedForBy.flatMap((r) => [...(r.node ? [r.node] : []), ...(r.named ? [r.named] : [])]),
      ...s.documents.links.filter((l) => l.kind !== "file").map((l) => l.at),
      ...(s.check ? [s.check] : []),
      ...s.rules.filter((r) => r.source.startsWith("node:")).map((r) => r.from),
      s.fields.id,
    ]);
    const stray = lastPanel()!.mono.filter((text) => !allowed.has(text) && !text.includes("…"));
    assert.deepStrictEqual(stray, [], "text in the editor's font that is not an address, a command or an id");
    // and the words are not: none of the core's words is among them
    const words = [s.description ?? "", ...s.rules.map((r) => r.lines[0]), ...s.waitsFor.map((r) => r.reason), lastPanel()!.under ?? "", lastPanel()!.holder ?? ""].filter(Boolean);
    assert.deepStrictEqual(lastPanel()!.mono.filter((text) => words.includes(text)), [], "a word set in the editor's font");
    assert.ok(lastPanel()!.mono.length >= 3, `the probe sees the editor's font where it is used: ${JSON.stringify(lastPanel()!.mono)}`);
  });

  test("a parent shows its children as rows and the ones dropped under it", async () => {
    const store = await idOf("Store likes");
    api.tasksClick(`row:${store}`);
    await until("the panel of 1.1", () => lastPanel()?.id === store && lastPanel()!.head?.line === "Store likes");
    const panel = lastPanel()!;
    assert.deepStrictEqual(panel.children.map((r) => [r.number, r.line]), [["1.1.1", "Like"], ["1.1.2", "save_like"]]);
    assert.deepStrictEqual(panel.dropped.map((r) => [r.number, r.line, r.mark]), [["1.1.3", "count_likes", "✕"]], "count_likes was dropped by the test before");
    // a part's rows have their bars, and a bar adds up to the row's count
    const likes = last()!.rows.find((r) => r.line === "Store likes")!;
    assert.strictEqual(likes.bar.reduce((sum, piece) => sum + Number(piece.split(" ")[0]), 0), Number(likes.count!.split("/")[1]), "the bar is the leaves counted");
  });

  test("a leaf says who it is assigned to and the task above that says so, and the task that says it has it as its own", async () => {
    const save = await idOf("save_like");
    api.tasksClick(`row:${save}`);
    await until("the panel of save_like", () => lastPanel()?.id === save && lastPanel()!.head?.line === "save_like");
    // the fixture assigns *Add likes* to claude: save_like is two levels under it
    assert.deepStrictEqual(
      [sections().fields.assigned, sections().fields.assignedFrom, sections().fields.noCode, sections().fields.noCodeFrom],
      ["claude", "Add likes", false, null],
      "from above, with the task it is from; it writes code",
    );
    const likes = await idOf("Add likes");
    api.tasksClick(`row:${likes}`);
    await until("the panel of Add likes", () => lastPanel()?.id === likes && lastPanel()!.head?.line === "Add likes");
    assert.deepStrictEqual([sections().fields.assigned, sections().fields.assignedFrom], ["claude", null], "its own: from no one");
  });

  test("the Log tab has the made record, oldest first", async () => {
    api.tasksClick("tab:log");
    await until("the Log tab", () => lastPanel()?.tab === "log");
    const log = lastPanel()!.log;
    assert.deepStrictEqual([log[0].kind, log[0].by, log[0].text], ["made", "you", "plan"]);
    assert.ok(log.length >= 1);
    assert.deepStrictEqual(log.map((e) => e.when), [...log.map((e) => e.when)].sort(), "oldest first");
    api.tasksClick("tab:brief");
    await until("the Brief tab", () => lastPanel()?.tab === "brief");
  });

  test("a send-back run in a terminal on a proposed unit shows its SENT BACK line in the open panel", async function () {
    this.timeout(60_000);
    const follows = await idOf("Follow users");
    api.tasksClick(`row:${follows}`);
    await until("the panel of the unit", () => lastPanel()?.id === follows && lastPanel()!.head?.state === "proposed");
    assert.strictEqual(sections().sentBack, null, "nothing was sent back yet");
    vnoc(["send-back", follows, "only the posts of users one follows"]);
    await until("the SENT BACK line", () => sections().sentBack?.text === "only the posts of users one follows", 30_000);
    assert.strictEqual(sections().sentBack!.by, "you", "who sent it back");
  });

  test("As the agent reads it opens the brief `vnoc task show` prints, in a read-only tab, and opened again it is what the core says now", async function () {
    this.timeout(60_000);
    const follows = await idOf("Follow users");
    api.tasksClick(`row:${follows}`);
    await until("the panel of the unit", () => lastPanel()?.id === follows && lastPanel()!.head?.line === "Follow users");
    api.tasksClick("brief");
    await until("the brief in an editor tab", () => vscode.window.activeTextEditor?.document.uri.scheme === "vnoc-task" && vscode.window.activeTextEditor.document.uri.path === `/${follows}/brief.txt`, 30_000);
    const editor = vscode.window.activeTextEditor!;
    assert.strictEqual(editor.document.getText(), show(follows), "the text the agent reads, whole");
    assert.ok(editor.document.getText().includes("only the posts of users one follows"), "its SENT BACK line is in it");
    assert.strictEqual((await vscode.workspace.fs.stat(editor.document.uri)).permissions, vscode.FilePermission.Readonly);
    await assert.rejects(Promise.resolve(vscode.workspace.fs.writeFile(editor.document.uri, Buffer.from("x"))), "it is not written");
    await vscode.commands.executeCommand("workbench.action.closeActiveEditor");
    // a change in the store, then the brief again: what the core says now
    vnoc(["send-back", follows, "and no one else's"]);
    await until("the SENT BACK line to change", () => sections().sentBack?.text === "and no one else's", 30_000);
    api.tasksClick("brief");
    await until("the brief again", () => vscode.window.activeTextEditor?.document.uri.path === `/${follows}/brief.txt` && vscode.window.activeTextEditor.document.getText().includes("and no one else's"), 30_000);
    assert.strictEqual(vscode.window.activeTextEditor!.document.getText(), show(follows));
    await vscode.commands.executeCommand("workbench.action.closeActiveEditor");
  });

  test("closing it leaves the canvas as it was, and the task stays selected; its row again brings the panel back", async function () {
    this.timeout(60_000);
    const tabs = canvasTabs().length;
    const session = JSON.stringify(api.session());
    const task = api.taskSelected()!;
    assert.ok(task, "a task is selected");
    api.tasksClick("close");
    await until("the panel to close", () => lastPanel()?.id === null && lastPanel()!.head === null);
    assert.strictEqual(api.taskSelected(), task, "the ✕ closes this panel only: the window's selection is the task still");
    assert.strictEqual(api.tasksDrawn().at(-1)?.selected, task, "its row in TASKS is still the selected one");
    assert.strictEqual(canvasTabs().length, tabs, "the canvas tab is still there");
    assert.strictEqual(JSON.stringify(api.session()), session, "the session is as it was: a task is not a context");
    assert.deepStrictEqual(api.webviewErrors(), [], "no page showed an error");
    // the row of the same task, clicked again: the panel that was closed is there again
    api.tasksClick(`row:${task}`);
    await until("the panel again", () => lastPanel()?.id === task && lastPanel()!.head !== null, 30_000);
    // and closed again, for the test that follows
    api.tasksClick("close");
    await until("closed again", () => lastPanel()?.id === null);
  });
});

suite("a narrow tree", () => {
  const settle = (ms = 400) => new Promise((resolve) => setTimeout(resolve, ms));
  /** Holds the tree at about `target` px (the page does it: the host's commands that move the sidebar's edge do nothing in a window that has no focus) and waits for the page to say it was drawn so. */
  async function sidebarAbout(target: number | null) {
    api.tasksClick(`width:${target ?? ""}`);
    if (target === null) return;
    await until(`the tree to be drawn ${target} px wide`, () => Math.abs(last()!.width - target) <= 16);
    await settle(400);
  }
  const first = (line: string) => line.slice(0, 12);

  test("a hovered row's buttons keep their room: at 460 px the bar, the count and the word of a unit are all drawn and the buttons stand beside them, nothing moves; at 210 px they float and the name keeps its 12 characters", async function () {
    this.timeout(180_000);
    const row = (id: string) => last()!.rows.find((r) => r.id === id)!;
    const meets = (a: [number, number], b: [number, number]) => a[0] < b[1] - 0.5 && b[0] < a[1] - 0.5;
    try {
      for (let again = 0; again < 8 && last()!.rows.some((r) => r.open === false); again++) {
        api.tasksClick(`open:${last()!.rows.find((r) => r.open === false)!.id}`);
        await settle(250);
      }
      await sidebarAbout(460);
      assert.ok(last()!.width >= 300, `the tree is wider than 300 px: ${last()!.width}`);
      // a unit with a bar, a count and a word on its right (a plan that waits for you), and a leaf
      const unit = last()!.rows.find((r) => r.depth === 0 && r.count !== null && r.right !== null && r.shown?.boxes.bar && r.controls.length > 0);
      assert.ok(unit, `a unit that shows its bar, its count and its word: ${JSON.stringify(last()!.rows.map((r) => [r.number, r.right, r.count, r.shown?.boxes]))}`);
      const leaf = last()!.rows.find((r) => r.open === null && r.depth > 0 && r.controls.length > 0)!;
      assert.ok(leaf, "a leaf with a button");
      const before = { unit: unit.shown!.boxes, leaf: leaf.shown!.boxes };
      // the room is kept before any hover: empty, not shown
      assert.ok(before.unit.actions !== null && !before.unit.actions.shown, "the column is kept, and empty until hover");
      // buttons: ⌖ + ⋯ on a unit where the core allows them; a leaf has the ones its `allows` gives
      const buttons = (r: typeof unit) => r.controls.length + (r.open !== null ? 1 : 0);
      assert.strictEqual(before.unit.actions!.at[1] - before.unit.actions!.at[0], buttons(unit) * 18, `a unit keeps ${buttons(unit)} buttons' room`);
      assert.strictEqual(before.leaf.actions!.at[1] - before.leaf.actions!.at[0], buttons(leaf) * 18, `a leaf keeps ${buttons(leaf)} button's room: ${leaf.controls.join()}`);
      // hovered: the buttons show in their column, and every part of the right side is where it was
      api.tasksClick(`hover:${unit.id}`);
      await until("the unit's buttons shown", () => row(unit.id).shown?.boxes.actions?.shown === true);
      const hovered = row(unit.id).shown!.boxes;
      for (const part of ["bar", "count", "right"] as const) {
        assert.deepStrictEqual(hovered[part], before.unit[part], `the ${part} of the unit did not move on hover`);
        assert.ok(hovered[part] !== null && !meets(hovered[part]!, hovered.actions!.at), `the buttons do not meet the ${part}: ${JSON.stringify(hovered)}`);
      }
      assert.deepStrictEqual(hovered.actions!.at, before.unit.actions!.at, "the column did not move");
      assert.strictEqual(row(unit.id).shown!.name, unit.line, "the whole name still shows");
      // the other rows did not move either
      assert.deepStrictEqual(row(leaf.id).shown!.boxes, before.leaf);
      api.tasksClick(`hover:${leaf.id}`);
      await until("the leaf's button shown", () => row(leaf.id).shown?.boxes.actions?.shown === true && row(unit.id).shown?.boxes.actions?.shown === false);
      assert.strictEqual(row(leaf.id).shown!.boxes.actions!.at[1] - row(leaf.id).shown!.boxes.actions!.at[0], buttons(leaf) * 18);
      // at 210 px the column is not kept: the buttons float over the end of the row, and the name keeps its first 12 characters (TK38a)
      api.tasksClick(`hover:${unit.id}`);
      await sidebarAbout(210);
      await until("the unit's buttons floating", () => row(unit.id).shown?.boxes.actions?.shown === true);
      const narrow = row(unit.id);
      assert.ok(narrow.shown!.name.length >= Math.min(12, unit.line.length) && unit.line.startsWith(narrow.shown!.name), `${unit.number} keeps its name at 210 px: ${JSON.stringify(narrow.shown!.name)}`);
      assert.strictEqual(narrow.shown!.bar, false, "no bar under 240 px");
      api.tasksClick("hover:");
      await until("the buttons gone", () => row(unit.id).shown?.boxes.actions === null);
    } finally {
      api.tasksClick("hover:");
      await sidebarAbout(null);
    }
    assert.deepStrictEqual(api.webviewErrors(), [], "no page showed an error");
  });

  test("at about 210 px every row shows the first 12 characters of its name or title, and no bar is drawn; at 400 px the parents' bars are", async function () {
    this.timeout(180_000);
    try {
      // everything unfolded
      for (let again = 0; again < 8 && last()!.rows.some((r) => r.open === false); again++) {
        api.tasksClick(`open:${last()!.rows.find((r) => r.open === false)!.id}`);
        await settle(250);
      }
      assert.ok(last()!.rows.every((r) => r.open !== false), "every parent is unfolded");
      assert.ok(last()!.rows.some((r) => r.depth === 2), "the leaves are on screen");

      await sidebarAbout(210);
      const narrow = last()!;
      assert.ok(narrow.width <= 240, `the tree is narrow: ${narrow.width} px`);
      for (const r of narrow.rows) {
        assert.ok(r.shown, `row ${r.number} was measured`);
        const want = Math.min(12, r.line.length);
        assert.ok(r.shown.name.length >= want, `${r.number} ${r.line} shows ${JSON.stringify(r.shown.name)} at ${narrow.width} px: the first ${want} characters are ${JSON.stringify(first(r.line))}`);
        assert.ok(r.line.startsWith(r.shown.name), `${r.number} shows the beginning of its name: ${JSON.stringify(r.shown.name)}`);
        assert.strictEqual(r.shown.bar, false, `${r.number} draws no bar at ${narrow.width} px`);
      }
      assert.ok(narrow.rows.some((r) => r.bar.length > 0), "the core still gives its bars: the page chooses what to draw");

      await sidebarAbout(400);
      const wide = last()!;
      assert.ok(wide.width >= 370, `the tree is wide: ${wide.width} px`);
      const parents = wide.rows.filter((r) => r.bar.length > 0);
      assert.ok(parents.length >= 3, "there are parents with bars");
      for (const r of parents) assert.strictEqual(r.shown!.bar, true, `${r.number} ${r.line} draws its bar at ${wide.width} px`);
      for (const r of wide.rows) assert.strictEqual(r.shown!.name, r.line, `${r.number} shows its whole name at ${wide.width} px`);
    } finally {
      await sidebarAbout(null);
    }
    assert.deepStrictEqual(api.webviewErrors(), [], "no page showed an error");
  });
});
