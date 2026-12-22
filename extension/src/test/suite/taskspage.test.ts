import * as assert from "assert";
import { spawnSync } from "child_process";
import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";

import type { Notes } from "@vnoc/shared/messages";
import type { TasksBacklog, TasksBoard, TasksList, TasksOrder, TasksOverview, TasksPageState, TasksTurn } from "@vnoc/shared/tasks.ts";
import { approveTop, canvasTabs, guarded, soft, until } from "./util";

// The Tasks page, in a real window, on Miniblog (docs/29-tasks/build/05 TK33; `runTest.ts` gives this suite a window of its own, a copy of `crates/vnoc/tests/fixtures/miniblog` made a git repository).
// The plans are made by the built `vnoc task plan`, in another process, as a terminal would. The suite cannot see the page, so it reads what the page posts (`tasksPageDrawn`: the words it drew, the rows
// that were on screen) and presses through the host (`tasksPageClick`).

type Drawn = Extract<Notes, { type: "tasksPageDrawn" }>;
interface Api {
  tasksPageDrawn(): Drawn[];
  tasksPageOpen(opts?: { focus?: string; turn?: boolean }): void;
  tasksPageIsOpen(): boolean;
  tasksPageClose(): void;
  tasksPageClick(what: string): void;
  tasksPageKept(): TasksPageState | null;
  tasksPageForget(): Thenable<void>;
  tasksDrawn(): Extract<Notes, { type: "tasksDrawn" }>[];
  taskDrawn(): Extract<Notes, { type: "taskDrawn" }>[];
  tasksClick(what: string): void;
  taskSelected(): string | null;
  taskSelect(id: string | null): void;
  taskSelectOnPage(id: string | null): void;
  tasksStatusClick(): void;
  sidebarOpen(): boolean;
  webviewErrors(): string[];
  cli: { binaryPath(): string | undefined; driverPaths(): string[] };
  request<T>(method: string, params?: object): Promise<T>;
  answerTaskInputs(answers: (string | undefined)[] | null): void;
  answerTaskMessages(answers: (string | undefined)[] | null): void;
}
let api: Api;

// the hooks of this file wait for the core: when it has stopped answering they stand aside (`soft`), and each test fails at once
const suiteSetup = (fn: (this: Mocha.Context) => unknown) => globalThis.suiteSetup(soft(fn));

const workspace = () => vscode.workspace.workspaceFolders![0].uri.fsPath;
const planFile = (name: string) => fs.readFileSync(path.join(vscode.extensions.getExtension("vnoc.vnoc")!.extensionPath, "..", "crates/vnoc/tests/fixtures/miniblog-plan", name), "utf8");

/** `vnoc task <args>` in the workspace, as a terminal runs it. `agent`: the command is an agent's, not yours. */
function vnoc(args: string[], input = "", agent = false): string {
  const driver = api.cli.driverPaths().find((p) => p.includes("python"));
  const as = agent ? [] : ["--as", "you"];
  const env: NodeJS.ProcessEnv = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
  for (const name of ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "AI_AGENT", "VNOC_AGENT"]) delete env[name];
  if (agent) Object.assign(env, { CLAUDECODE: "1", CLAUDE_CODE_SESSION_ID: "the-suite" });
  const run = spawnSync(api.cli.binaryPath()!, ["--driver", driver!, "task", ...args, ...as], { cwd: workspace(), encoding: "utf8", input, timeout: 120_000, env });
  assert.strictEqual(run.status, 0, `vnoc task ${args.join(" ")}: ${run.stderr}${run.stdout}`);
  return run.stdout;
}

/** Plans one file of the fixture under the project's top task. Gives the id of the first task it made. */
function plan(file: string, top?: string, agent = false): string {
  const body = planFile(`${file}.toml`).replaceAll('"TOP"', `"${top ?? ""}"`);
  return JSON.parse(vnoc(["plan", "--file", "-", "--json"], body, agent)).answer.tasks[0].id;
}

/** A plan of 4 units of 5 parts of 10 leaves each (about 225 tasks): each leaf makes a function of its own, in a file no task creates, and reads the one before it in its part. The first unit starts with a part of one leaf that creates the folder `blog/big`: the plan names it, the core makes none. */
function bigPlan(top: string): string {
  const out: string[] = [];
  for (let u = 0; u < 4; u++) {
    out.push(`[[task]]\nkey = "u${u}"\nunder = "${top}"\ntitle = "Unit ${u + 1}"\ndescription = "a made-up unit of leaves, to draw"\nkind = "feature"\n`);
    if (u === 0) out.push(`[[task]]\nkey = "u0f"\nunder = "u0"\ntitle = "Make the folder"\n`, `[[task]]\nkey = "u0f0"\nunder = "u0f"\ncreates = "blog/big"\nnode-kind = "folder"\ndescription = "the folder the made-up units write into"\n`);
    for (let p = 0; p < 5; p++) {
      out.push(`[[task]]\nkey = "u${u}p${p}"\nunder = "u${u}"\ntitle = "Part ${p + 1}"\n`);
      for (let l = 0; l < 10; l++) {
        // each step builds on the one before it: what it reads is what it waits for
        const builds = l > 0 ? `\n[[task.reads]]\nnode = "blog/big/u${u}p${p}.py::u${u}_p${p}_leaf_${l - 1}"\nwhy = "builds on the step before it"\n` : "";
        out.push(`[[task]]\nkey = "u${u}p${p}l${l}"\nunder = "u${u}p${p}"\ncreates = "blog/big/u${u}p${p}.py::u${u}_p${p}_leaf_${l}"\nnode-kind = "function"\ndescription = "makes step ${l + 1} of part ${p + 1} of unit ${u + 1}"\n${builds}`);
      }
    }
  }
  return out.join("\n");
}

const last = (): Drawn | undefined => api.tasksPageDrawn().at(-1);
/** The panel under the canvas, as it last drew itself: its `id` is null while it is closed. */
const dock = () => api.taskDrawn().at(-1);
const list = (params: object = {}) => api.request<TasksList>("vnoc/tasksList", params);
const overviewOf = (params: object = {}) => api.request<TasksOverview>("vnoc/tasksOverview", params);
const day = (ahead: number): string => {
  const d = new Date(Date.now() + ahead * 86_400_000);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
};
/** The id of the task with this number (the core's own List says it). */
const idOfNumber = async (number: string): Promise<string> => {
  const rows = (await list({ show: "leaves" })).groups.flatMap((g) => g.rows);
  const parents = (await list({})).groups.flatMap((g) => g.rows);
  const row = [...parents, ...rows].find((r) => r.number === number);
  assert.ok(row, `the core has no task numbered ${number}`);
  return row.id;
};
const tabs = () => vscode.window.tabGroups.all.flatMap((g) => g.tabs).filter((t) => t.input instanceof vscode.TabInputWebview && t.input.viewType.endsWith("vnoc.tasks"));

suiteSetup(async function () {
  this.timeout(120_000);
  api = guarded(await vscode.extensions.getExtension("vnoc.vnoc")!.activate());
  await vscode.commands.executeCommand("vnoc.structure.focus");
  await until("the STRUCTURE page to exist", () => api.sidebarOpen(), 30_000);
  await until("the TASKS section to draw", () => api.tasksDrawn().length > 0, 30_000);
});

suiteTeardown(async () => {
  api?.tasksPageClose();
  await api?.tasksPageForget();
});

suite("The Tasks page", () => {
  let top = "";
  let likes = "";

  test("on a folder with no plan the page says what a plan is in two lines and gives the line to hand an agent", async function () {
    this.timeout(60_000);
    await api.tasksPageForget();
    await vscode.commands.executeCommand("vnoc.openTasks");
    await until("the page to draw", () => api.tasksPageIsOpen() && last() !== undefined && last()!.message !== null, 30_000);
    assert.strictEqual(tabs().length, 1);
    assert.strictEqual(tabs()[0].label, "V-NOC Tasks");
    assert.ok(last()!.message!.includes("no tasks yet"), `the message: ${last()!.message}`);
    assert.deepStrictEqual(last()!.crumbs, [path.basename(workspace())], "with no plan the head says the folder the project is in");
    assert.strictEqual(last()!.hint!.lines.length, 2);
    assert.strictEqual(last()!.hint!.copy, "Plan this as tasks: run `vnoc guide task` first");
    assert.strictEqual(last()!.rowsTotal, 0);
    assert.strictEqual(fs.existsSync(path.join(workspace(), ".git", "vnoc")), false, "looking makes no folder");
  });

  test("the page opens on the Overview, and a plan written in a terminal appears in it without a click", async function () {
    this.timeout(120_000);
    top = plan("miniblog");
    likes = plan("likes", top);
    approveTop(workspace(), top);
    plan("follows", top, true);
    await until("the Overview of the three units", () => last()?.overview?.work.rows.length === 2 && last()!.message === null, 60_000);
    const drawn = last()!;
    const o = drawn.overview!;
    assert.strictEqual(drawn.view, "overview", "the first time, the Overview");
    assert.strictEqual(tabs().length, 1);
    assert.deepStrictEqual(drawn.crumbs, ["Miniblog"], "at the top: the project's name and no path");
    assert.strictEqual(drawn.back, false);
    assert.strictEqual(o.title, "Miniblog");
    assert.strictEqual(o.size, "2 tasks · 9 leaves");
    assert.ok(o.counts.includes("proposed"), o.counts);
    // the parts, in the order of the page: the left column, then the right; *late · due soon* only with a date
    assert.deepStrictEqual(o.parts, ["your-turn", "work", "lately", "next-up", "stuck", "busy", "documents"]);
    // *your turn* is the core's: the plan nobody approved, with its count
    const turn = await api.request<TasksTurn>("vnoc/tasksTurn");
    assert.strictEqual(o.yourTurn.count, turn.count);
    assert.strictEqual(o.yourTurn.count, 1);
    assert.deepStrictEqual(o.yourTurn.rows.map((r) => r.id), turn.rows.map((r) => r.id));
    assert.ok(o.yourTurn.rows[0].text.includes("Follow users"), o.yourTurn.rows[0].text);
    // the work: a card for each unit, in work first, then the proposed
    const core = await overviewOf();
    assert.deepStrictEqual(o.work.rows.map((r) => r.id), core.work.rows.map((r) => r.id));
    assert.ok(o.work.rows[0].text.includes("Add likes") && o.work.rows[1].text.includes("Follow users"), JSON.stringify(o.work.rows));
    assert.strictEqual(o.work.count, 2);
    // what has nothing says so in the core's words
    assert.strictEqual(o.documents.empty, core.documents.empty);
    assert.ok(o.nextUp.rows.length > 0 && o.lately.rows.length > 0);
    // stuck is what will not move unless someone acts: here every leaf that waits waits for one that can move
    assert.strictEqual(o.stuck.rows.length, 0);
    assert.strictEqual(o.stuck.empty, "nothing is stuck");
    assert.strictEqual(o.drafts, null);
    assert.strictEqual(drawn.panel, null, "the panel is closed until a task is selected");
  });

  test("focusing a card of the work shows that unit's Overview; 2 is the List with the same focus; 1 and Backspace come back", async function () {
    this.timeout(60_000);
    api.tasksPageClick(`focus:${likes}`);
    await until("the Overview of likes", () => last()!.focus === likes && last()!.overview?.title === "1 Add likes", 30_000);
    assert.deepStrictEqual(last()!.crumbs, ["Miniblog", "1 Add likes"]);
    assert.strictEqual(last()!.overview!.titles, 1, "the focus is named once: by the page's head line");
    assert.strictEqual(last()!.back, true);
    const o = last()!.overview!;
    assert.strictEqual(o.size, "6 leaves · 6 nodes · 5 files");
    assert.ok(o.work.rows.length >= 2 && o.work.rows.every((r) => /\b1\.\d/.test(r.text)), JSON.stringify(o.work.rows));
    assert.strictEqual(o.yourTurn.count, 0, "the plan that waits for you is another unit's");
    assert.strictEqual(o.yourTurn.empty, "nothing waits for you");
    api.tasksPageClick("key:2");
    await until("the List with the same focus", () => last()!.view === "list" && last()!.focus === likes && last()!.rows.length > 0 && last()!.overview === null, 30_000);
    assert.ok(last()!.rows.every((r) => r.number!.startsWith("1.")), JSON.stringify(last()!.rows.map((r) => r.number)));
    api.tasksPageClick("key:1");
    await until("the Overview again", () => last()!.view === "overview" && last()!.overview?.title === "1 Add likes", 30_000);
    api.tasksPageClick("key:Backspace");
    await until("the project's Overview", () => last()!.focus === null && last()!.overview?.title === "Miniblog", 30_000);
    // the view and the focus are kept for the workspace
    api.tasksPageClick("view:list");
    await until("the List", () => last()!.view === "list" && last()!.rows.length > 0, 30_000);
    await until("kept", () => api.tasksPageKept()?.view === "list", 30_000);
  });

  test("the List: the units folded, with its columns", async function () {
    this.timeout(120_000);
    await until("the three units", () => last()?.rows.map((r) => r.number).join() === "1,2" && last()!.message === null, 60_000);
    const drawn = last()!;
    assert.deepStrictEqual(drawn.rows.map((r) => r.line), ["Add likes", "Follow users"], "units, and nothing under them yet");
    assert.deepStrictEqual(drawn.columns, ["#", "Task", "State", "Who / waits for", "Size", "Due", "Kind", "Changed"]);
    assert.deepStrictEqual(drawn.crumbs, ["Miniblog"], "at the top: the project's name, as the top task has it, and no path");
    assert.strictEqual(drawn.back, false, "no ← at the top");
    assert.ok(drawn.summary.startsWith("9 leaves"), drawn.summary);
    assert.strictEqual(drawn.group, "plan");
    assert.strictEqual(drawn.show, "all");
    assert.strictEqual(drawn.panel, null, "the panel is closed until a task is selected");
    assert.strictEqual(drawn.rows[0].kind, "feature");
    assert.ok(drawn.rows[0].size.includes("nodes"), `size: ${drawn.rows[0].size}`);
    assert.strictEqual(drawn.rows.every((r) => r.open === false), true, "every unit is folded");
  });

  test("unfolding a unit shows its parts, one level at a time", async () => {
    api.tasksPageClick(`open:${likes}`);
    await until("the parts of likes", () => last()!.rows.some((r) => r.number === "1.1"));
    assert.ok(!last()!.rows.some((r) => r.number === "1.1.2"), "not their leaves");
    const part = await idOfNumber("1.1");
    api.tasksPageClick(`open:${part}`);
    await until("the leaves of 1.1", () => last()!.rows.some((r) => r.number === "1.1.2"));
    assert.strictEqual(last()!.rows.find((r) => r.number === "1.1.2")!.line, "save_like");
    api.tasksPageClick(`shut:${likes}`);
    await until("folded again", () => !last()!.rows.some((r) => r.number === "1.1"));
  });

  test("focus on likes shows only its tasks and the crumbs; Backspace goes back to the top", async () => {
    api.tasksPageClick(`focus:${likes}`);
    await until("the focus", () => last()!.focus === likes && last()!.rows.length > 0);
    assert.deepStrictEqual(last()!.crumbs, ["Miniblog", "1 Add likes"], "focused, the path starts with the name");
    assert.strictEqual(last()!.back, true, "and there is a way back");
    assert.ok(last()!.rows.every((r) => r.number!.startsWith("1.")), JSON.stringify(last()!.rows.map((r) => r.number)));
    assert.ok(last()!.summary.startsWith("6 leaves"), last()!.summary);
    api.tasksPageClick("key:Backspace");
    await until("back at All tasks", () => last()!.focus === null && last()!.rows.some((r) => r.number === "2"));
    assert.deepStrictEqual(last()!.crumbs, ["Miniblog"]);
    assert.strictEqual(last()!.back, false);
  });

  test("search keeps what the core found and its parents; clearing it brings the plan back", async () => {
    api.tasksPageClick("search:count");
    await until("the search", () => last()!.found !== null && last()!.search === "count");
    assert.ok(last()!.found! >= 1 && last()!.found! < last()!.total, `found ${last()!.found} of ${last()!.total}`);
    assert.ok(last()!.rows.some((r) => r.line === "count_likes" && r.matched));
    assert.ok(last()!.rows.some((r) => r.number === "1.1" && !r.matched), "its part is kept, and is not a find");
    api.tasksPageClick("search:qqqqq");
    await until("nothing found", () => last()!.found === 0 && last()!.rows.length === 0);
    api.tasksPageClick("search:");
    await until("the plan again", () => last()!.found === null && last()!.rows.length >= 2);
  });

  test("group by the node's file lists a head for each file, with its count, and leaves only", async () => {
    api.tasksPageClick("group:file");
    await until("the groups", () => last()!.group === "file" && last()!.groups.length > 1);
    const file = last()!.groups.find((g) => g.title === "blog/store/likes.py");
    assert.ok(file && file.count >= 2, JSON.stringify(last()!.groups));
    assert.ok(last()!.rows.every((r) => r.depth === 0), "a flat list");
    api.tasksPageClick("group:plan");
    await until("the plan again", () => last()!.group === "plan" && last()!.groups.length === 0);
  });

  test("a column's head sorts, and a hidden column is not drawn; both are kept for the workspace", async function () {
    this.timeout(60_000);
    api.tasksPageClick("sort:task");
    api.tasksPageClick("sort:task");
    await until("sorted by task, descending", () => last()!.sort === "-task");
    assert.deepStrictEqual(last()!.rows.filter((r) => r.depth === 0).map((r) => r.line), ["Follow users", "Add likes"]);
    api.tasksPageClick("sort:task");
    await until("not sorted", () => last()!.sort === null);
    api.tasksPageClick("hide:size");
    await until("size is gone", () => !last()!.columns.includes("Size"));
    assert.deepStrictEqual(last()!.hidden, ["size"]);
    await until("kept", () => api.tasksPageKept()?.hidden.join() === "size");
    api.tasksPageClick("hide:size");
    await until("size is back", () => last()!.columns.includes("Size"));
  });

  test("a click on a row selects it everywhere and opens the page's panel, and nothing else comes up", async function () {
    this.timeout(60_000);
    const before = canvasTabs().length;
    const save = await idOfNumber("1.1.2");
    api.tasksPageClick("focus:" + likes);
    await until("the focus", () => last()!.rows.some((r) => r.number === "1.1.2") || last()!.focus === likes);
    api.tasksPageClick(`open:${await idOfNumber("1.1")}`);
    await until("the leaf is there", () => last()!.rows.some((r) => r.number === "1.1.2"));
    api.tasksPageClick(`row:${save}`);
    await until("the panel", () => last()!.panel === save && last()!.panelHead === "1.1.2 save_like", 30_000);
    assert.strictEqual(api.taskSelected(), save, "the host holds it");
    // the panel on the page is the blocks of layout A, as the dock's is
    await until("the blocks", () => last()!.panelBlocks.length > 0, 30_000);
    const blocks = last()!.panelBlocks;
    assert.deepStrictEqual(blocks.map((b) => b.name), ["Description", "Documents", "Write", "Reads", "Waits for", "Waited for by", "Fields"]);
    assert.deepStrictEqual(blocks.filter((b) => b.count !== null).map((b) => `${b.name} ${b.count}`).slice(0, 4), ["Documents 3", "Write 1", "Reads 1", "Waits for 1"]);
    await until("the TASKS section has it", () => api.tasksDrawn().at(-1)?.selected === save);
    assert.strictEqual(canvasTabs().length, before, "a click selects, and never moves you to another tab");
    assert.strictEqual(last()!.rows.find((r) => r.id === save)!.selected, true);
  });

  test("the page's ✕ closes its panel and the task stays selected; the same row again opens it", async () => {
    const save = api.taskSelected()!;
    api.tasksPageClick("panel:close");
    await until("the panel is closed", () => last()!.panel === null);
    assert.strictEqual(api.taskSelected(), save, "the selection is the window's");
    api.tasksPageClick(`row:${save}`);
    await until("the panel again", () => last()!.panel === save);
  });

  test("a task selected in the TASKS section is selected on the page, and the other way", async () => {
    const store = await idOfNumber("1.1.3");
    api.taskSelect(store);
    await until("the page follows", () => last()!.selected === store && last()!.panel === store, 30_000);
    assert.strictEqual(last()!.rows.find((r) => r.id === store)?.selected, true);
  });

  test("each panel closes on its own ✕: the dock's leaves the page's open, the page's leaves the dock's, and the task stays selected", async function () {
    this.timeout(90_000);
    const save = await idOfNumber("1.1.2");
    api.taskSelect(save);
    await until("both panels show it", () => last()!.panel === save && dock()?.id === save && dock()!.head !== null, 30_000);
    api.tasksClick("close");
    await until("the dock's panel is closed", () => dock()?.id === null && dock()!.head === null);
    assert.strictEqual(last()!.panel, save, "the page's panel is open still");
    assert.strictEqual(api.taskSelected(), save, "the selection is the window's");
    api.tasksPageClick("panel:close");
    await until("the page's panel is closed", () => last()!.panel === null);
    assert.strictEqual(api.taskSelected(), save, "still");
    assert.strictEqual(last()!.selected, save, "and the page still has its row selected");
    // a click outside the page on the same task brings the dock's panel back, and not the page's
    api.taskSelect(save);
    await until("the dock's panel again", () => dock()?.id === save && dock()!.head !== null, 30_000);
    assert.strictEqual(last()!.panel, null, "the page's panel opens on a click on the page");
    api.tasksPageClick(`row:${save}`);
    await until("the page's panel again", () => last()!.panel === save);
  });

  test("Your turn drops over the List with the plan nobody approved; Look selects the task and closes the list", async function () {
    this.timeout(60_000);
    api.tasksPageClick("focus:");
    await until("All tasks", () => last()!.focus === null);
    api.tasksPageClick("turn");
    await until("the list", () => last()!.turnOpen && last()!.turnCount === 1, 30_000);
    const follows = await idOfNumber("2");
    api.tasksPageClick(`look:${follows}`);
    await until("selected, and closed", () => !last()!.turnOpen && last()!.selected === follows && last()!.panel === follows, 30_000);
    assert.strictEqual(last()!.focus, null, "the view keeps its focus");
  });

  test("the page's panel goes under the rows when the page is narrow, and beside them when it is wide", async () => {
    api.tasksPageClick("width:600");
    await until("narrow", () => last()!.narrow && last()!.panel !== null);
    api.tasksPageClick("width:1400");
    await until("wide", () => !last()!.narrow && last()!.panel !== null);
    api.tasksPageClick("width:"); // the page's own width again
  });

  test("closing the page and opening it again comes back to the same focus, group and fold", async function () {
    this.timeout(60_000);
    api.tasksPageClick(`focus:${likes}`);
    await until("the focus", () => last()!.focus === likes);
    api.tasksPageClick("group:state");
    await until("the group", () => last()!.group === "state");
    await until("kept", () => api.tasksPageKept()?.focus === likes && api.tasksPageKept()?.group === "state", 30_000);
    api.tasksPageClose();
    await until("closed", () => !api.tasksPageIsOpen());
    const before = api.tasksPageDrawn().length;
    await vscode.commands.executeCommand("vnoc.openTasks");
    await until("drawn again", () => api.tasksPageDrawn().length > before && last()!.focus === likes && last()!.group === "state", 30_000);
    assert.deepStrictEqual(last()!.crumbs, ["Miniblog", "1 Add likes"]);
  });

  test("the panel's left edge drags to resize it: the width is kept for the window across a close and an open, and at its widest the List keeps its room", async function () {
    this.timeout(90_000);
    api.tasksPageClick("width:1400");
    api.tasksPageClick(`row:${likes}`);
    await until("the panel beside the rows", () => !last()!.narrow && last()!.panel === likes && last()!.panelWidth !== null, 30_000);
    assert.strictEqual(last()!.panelWidth, 420, "until it is dragged");
    api.tasksPageClick("panelwidth:640");
    await until("640", () => last()!.panelWidth === 640, 30_000);
    await until("kept", () => api.tasksPageKept()?.panel === 640, 30_000);
    // the least, and the most: the List keeps the three columns that stay, each at its least (56 + 180 + 104), and the bar
    api.tasksPageClick("panelwidth:10");
    await until("the least", () => last()!.panelWidth === 300, 30_000);
    api.tasksPageClick("panelwidth:5000");
    await until("the most", () => last()!.panelWidth === 1400 - 346, 30_000);
    assert.ok(1400 - last()!.panelWidth! >= 346, "the List keeps its room");
    // closed and opened again: the width is the one kept
    api.tasksPageClick("panelwidth:640");
    await until("kept again", () => api.tasksPageKept()?.panel === 640, 30_000);
    api.tasksPageClose();
    await until("closed", () => !api.tasksPageIsOpen());
    const before = api.tasksPageDrawn().length;
    await vscode.commands.executeCommand("vnoc.openTasks");
    await until("drawn again", () => api.tasksPageDrawn().length > before && last()!.panel !== null, 30_000);
    api.tasksPageClick("width:1400");
    await until("640 again", () => last()!.panelWidth === 640, 30_000);
    api.tasksPageClick("width:");
  });

  test("`⌖` and the status bar open the page where they were asked to: focused, or on Your turn", async function () {
    this.timeout(60_000);
    api.tasksPageClose();
    await until("closed", () => !api.tasksPageIsOpen());
    api.tasksPageOpen({ focus: await idOfNumber("2") });
    await until("focused on follows", () => api.tasksPageIsOpen() && last()?.crumbs.join() === "Miniblog,2 Follow users", 30_000);
    api.tasksPageClick("focus:");
    await until("All tasks", () => last()!.focus === null);
    if (last()!.turnOpen) api.tasksPageClick("turn");
    await until("Your turn closed", () => !last()!.turnOpen);
    api.tasksStatusClick();
    await until("Your turn is open", () => last()!.turnOpen, 30_000);
  });

  test("one focus for the tree and the page: ⌖ in the tree focuses both, the bar leads back, Your turn is about the focus, and a reload keeps it", async function () {
    this.timeout(120_000);
    const tree = () => api.tasksDrawn().at(-1)!;
    const top = () => tree().rows.filter((r) => r.depth === 0).map((r) => r.line);
    const path = () => tree().crumbs.join(" › ");
    api.tasksClick("filter:all");
    // the test before left the page at All tasks: a click here to say so again would race the tree's first ⌖
    await until("All tasks in both", () => last()!.focus === null && path() === "" && top().includes("Add likes"), 30_000);
    api.tasksClick(`focusrow:${likes}`);
    await until("the tree under Add likes", () => path() === "Miniblog › 1 Add likes", 30_000);
    assert.deepStrictEqual(top(), ["Store likes", "Show them"]);
    await until("the page follows", () => last()!.focus === likes && last()!.crumbs.join() === "Miniblog,1 Add likes", 30_000);
    // Your turn is what waits at or under the focus; the number on the title is everything that waits
    api.tasksClick("filter:turn");
    await until("nothing under likes waits", () => tree().filter === "turn" && tree().empty === "nothing under Add likes waits for you", 30_000);
    assert.deepStrictEqual([tree().turn.length, tree().yourTurn], [0, 1]);
    api.tasksClick("filter:all");
    // ← goes one level up, which from Add likes is the top
    api.tasksClick("focusup");
    await until("the top again", () => path() === "" && top().includes("Add likes") && last()!.focus === null, 30_000);
    // ⌖ on the page moves the tree; ✕ clears both
    api.tasksPageClick(`focus:${likes}`);
    await until("the tree follows the page", () => path() === "Miniblog › 1 Add likes", 30_000);
    api.tasksClick("focusclear");
    await until("cleared", () => path() === "" && last()!.focus === null, 30_000);
    // Enter selects the parent under the cursor, then focuses on it
    api.tasksClick(`focusrow:${likes}`);
    await until("under likes", () => path() === "Miniblog › 1 Add likes", 30_000);
    const store = tree().rows.find((r) => r.line === "Store likes")!.id;
    api.tasksClick("key:ArrowDown");
    api.tasksClick("key:Enter");
    await until("Store likes selected", () => api.taskSelected() === store && tree().selected === store, 30_000);
    assert.strictEqual(path(), "Miniblog › 1 Add likes", "the first Enter only selects");
    api.tasksClick("key:Enter");
    await until("under Store likes", () => path() === "Miniblog › 1 Add likes › 1.1 Store likes" && last()!.focus === store, 30_000);
    api.tasksClick(`crumb:${likes}`);
    await until("the crumb leads back", () => path() === "Miniblog › 1 Add likes", 30_000);
    // a double-click (and ⊞) opens the page, on the window's focus
    api.tasksPageClose();
    await until("closed", () => !api.tasksPageIsOpen());
    let before = api.tasksPageDrawn().length;
    api.tasksClick(`dblclick:${likes}`);
    await until("the page on the focus", () => api.tasksPageIsOpen() && api.tasksPageDrawn().length > before && last()!.focus === likes && last()!.crumbs.join() === "Miniblog,1 Add likes", 30_000);
  });

  test("a plan of two hundred tasks is drawn only for what is on screen", async function () {
    this.timeout(180_000);
    await vscode.commands.executeCommand("vnoc.openTasks");
    vnoc(["plan", "--file", "-"], bigPlan(top));
    api.tasksPageClick("focus:");
    api.tasksPageClick("group:plan");
    api.tasksPageClick("show:leaves");
    await until("the leaves", () => last()!.show === "leaves" && last()!.rowsTotal >= 200, 90_000);
    assert.ok(last()!.rowsDrawn > 0 && last()!.rowsDrawn < last()!.rowsTotal / 2, `${last()!.rowsDrawn} drawn of ${last()!.rowsTotal}`);
    const first = last()!.rows[0].id;
    api.tasksPageClick("scroll:2400");
    await until("other rows", () => last()!.rows.length > 0 && last()!.rows[0].id !== first, 30_000);
    assert.ok(last()!.rowsDrawn < last()!.rowsTotal / 2, `${last()!.rowsDrawn} drawn of ${last()!.rowsTotal}`);
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("a parent outside its limit of children has a quiet count after its name: in the tree, the List and the head, with its tooltip, and a parent inside it has none", async function () {
    this.timeout(120_000);
    api.tasksPageClick("focus:");
    api.tasksPageClick("group:plan");
    api.tasksPageClick("show:all");
    // the core's List says it: Unit 1 has the part that makes the folder and five parts: six, one more than the limit; Miniblog has the three plans and the units: more than five
    const core = (await list({})).groups.flatMap((g) => g.rows);
    const unit = core.find((r) => r.line === "Unit 1");
    assert.ok(unit, "the core has Unit 1");
    assert.deepStrictEqual(unit.children, { count: 6, situation: "wide", words: "6 children: the limit is 2–5" });
    assert.strictEqual(core.find((r) => r.line === "Add likes")?.children, undefined, "two parts: inside");
    // the page draws the same on the row of the List, and on the head's name of the project
    await until("the page's row of Unit 1 with its count", () => last()?.rows.find((r) => r.line === "Unit 1")?.children?.count === 6, 60_000);
    assert.deepStrictEqual(last()!.rows.find((r) => r.line === "Unit 1")!.children, { count: 6, words: "6 children: the limit is 2–5" });
    assert.strictEqual(last()!.rows.find((r) => r.line === "Add likes")?.children, null, "a parent inside its limit has none");
    const said = (await list({})).project_children;
    assert.ok(said && said.situation === "wide" && said.count >= 6, `the core says the top is wide: ${JSON.stringify(said)}`);
    assert.deepStrictEqual(last()!.headChildren, [{ name: "Miniblog", count: said.count, words: said.words }], "the top has no row of its own: the head says it");
    // the TASKS section's tree draws it on the same row
    await until("the tree's row of Unit 1 with its count", () => api.tasksDrawn().at(-1)?.rows.find((r) => r.line === "Unit 1")?.children?.count === 6, 60_000);
    assert.strictEqual(api.tasksDrawn().at(-1)!.rows.find((r) => r.line === "Add likes")?.children, null);
    // focused on a wide unit, its own name in the head carries it
    api.tasksPageOpen({ focus: unit.id });
    await until("focused on Unit 1", () => last()?.focus === unit.id && last()!.headChildren.some((h) => h.name === "1 Unit 1" || h.name.endsWith("Unit 1")), 60_000);
    assert.deepStrictEqual(api.webviewErrors(), []);
    api.tasksPageClick("focus:");
  });

  test("the panel's waits are grouped by where the tasks are, a group opens one level at a time, and flat draws them all and is kept for the workspace", async function () {
    this.timeout(180_000);
    // the leaf that makes the folder of the big plan (the plan names it): every other leaf of it waits for this one
    const leaves = (await list({ show: "leaves" })).groups.flatMap((g) => g.rows);
    const folder = leaves.find((r) => /^\d+\.1\.1$/.test(r.number ?? "") && r.line.includes("big"));
    assert.ok(folder, `no leaf makes the folder: ${leaves.filter((r) => /\.1\.1$/.test(r.number ?? "")).map((r) => `${r.number} ${r.line}`).join(" | ")}`);
    const core = (await api.request<{ task: { sections: { waited_for_by: { tree: { kind: string; items?: { row: { number: string } }[]; row: { number: string } }[]; flat: unknown[] } } } }>("vnoc/task", { id: folder.id })).task.sections.waited_for_by;
    const topNumbers = core.tree.map((i) => i.row.number);
    const groups = core.tree.filter((i) => i.kind === "group");
    assert.ok(groups.length >= 2, "the other parts and units are groups");
    assert.ok(topNumbers.length < core.flat.length / 2, `${topNumbers.length} lines for ${core.flat.length} tasks`);
    api.taskSelectOnPage(folder.id);
    const block = (name: string) => last()!.panelBlocks.find((b) => b.name === name)?.waits ?? null;
    await until("the panel with its waits", () => last()!.panel === folder.id && block("Waited for by")?.items.length === topNumbers.length, 60_000);
    // grouped first, folded: what the core grouped, in its order, and nothing under a group
    let waits = block("Waited for by")!;
    assert.strictEqual(waits.mode, "tree");
    assert.deepStrictEqual(waits.items.map((i) => i.number), topNumbers);
    assert.deepStrictEqual(waits.items.map((i) => i.group), core.tree.map((i) => i.kind === "group"));
    assert.ok(waits.items.every((i) => i.depth === 0 && !i.open), "every group is folded");
    assert.ok(waits.items.filter((i) => i.group).every((i) => /^\d+ wait for this$/.test(i.words ?? "")), `the core's words: ${JSON.stringify(waits.items.map((i) => i.words))}`);
    // a group opens one level: its items, one level in, and no deeper
    const unit = groups[groups.length - 1];
    api.tasksPageClick(`waitsopen:${unit.row.number}`);
    await until("the group open", () => block("Waited for by")!.items.length > topNumbers.length, 30_000);
    waits = block("Waited for by")!;
    const at = waits.items.findIndex((i) => i.number === unit.row.number);
    assert.strictEqual(waits.items[at].open, true);
    const inner = waits.items.slice(at + 1, at + 1 + unit.items!.length);
    assert.deepStrictEqual(inner.map((i) => i.number), unit.items!.map((i) => i.row.number), "its children, as the core made them");
    assert.ok(inner.every((i) => i.depth === 1 && !i.open), "one level in, those that are groups folded");
    assert.strictEqual(waits.items.length, topNumbers.length + unit.items!.length, "nothing else came with it");
    // flat: every task of the core's list, in a line
    api.tasksPageClick("waitsmode:flat");
    await until("flat", () => block("Waited for by")?.mode === "flat" && block("Waits for") === null, 30_000);
    assert.strictEqual(block("Waited for by")!.items.length, core.flat.length, "every task, not a group");
    // kept for the workspace: the page closed and opened again draws it flat
    // (the old page's last note is still the newest until the new page says something: wait for a note made after it opened)
    const noted = api.tasksPageDrawn().length;
    api.tasksPageClose();
    await until("the page closed", () => !api.tasksPageIsOpen(), 30_000);
    await vscode.commands.executeCommand("vnoc.openTasks");
    await until("the new page draws", () => api.tasksPageDrawn().length > noted, 60_000);
    api.taskSelectOnPage(null);
    api.taskSelectOnPage(folder.id);
    await until("the panel again, flat", () => api.tasksPageDrawn().length > noted && last()?.panel === folder.id && block("Waited for by")?.mode === "flat", 60_000);
    assert.strictEqual(block("Waited for by")!.items.length, core.flat.length);
    // and back: the suite's other tests start grouped
    api.tasksPageClick("waitsmode:tree");
    await until("grouped again", () => block("Waited for by")?.mode === "tree", 30_000);
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("the Overview's parts are boxes: lately has every row, no higher than eight rows, and scrolls by itself; the page does not scroll, and the project's name is drawn once", async function () {
    this.timeout(180_000);
    api.tasksPageClick("focus:");
    api.tasksPageClick("view:overview");
    // the window of 1 400 × 900, less its title bar, the tab strip and the status bar: the page is held to what is left of it
    api.tasksPageClick("width:1400");
    api.tasksPageClick("height:800");
    // *lately* needs more than eight lines to scroll: each time a plan is sent back is a line
    const follows = await idOfNumber("2");
    for (let i = (await overviewOf()).lately.count; i < 14; i++) vnoc(["send-back", follows, `not yet, the ${i}th time`]);
    const core = await overviewOf();
    assert.ok(core.lately.count >= 14, `the core has ${core.lately.count} lines of lately`);
    assert.strictEqual(core.lately.rows.length, core.lately.count, "the core sends every row");
    await until(`the Overview with the ${core.lately.count} lines of lately (drawn: ${last()?.overview?.lately.rows.length}, view ${last()?.view}, focus ${last()?.focus})`, () => last()?.overview?.lately.rows.length === core.lately.count, 60_000);
    const o = last()!.overview!;
    assert.strictEqual(o.lately.count, core.lately.rows.length, "every line, not the first few and a count of the rest");
    assert.deepStrictEqual(o.lately.rows.map((r) => r.text), core.lately.rows.map((r) => `${r.words}${r.text}`), "each line as the core worded it: its time, then its words");
    const box = o.lately.box!;
    assert.ok(box.row > 0 && box.body <= 8 * box.row + 1, `lately's rows are ${box.body} px high, a row is ${box.row} px: at most eight rows`);
    assert.ok(box.content > box.body, `lately has ${box.content} px of rows in a box of ${box.body}: it scrolls`);
    assert.strictEqual(box.scrolled, 0);
    // every part is a box: the same, the rows inside it
    for (const part of [o.yourTurn, o.work, o.nextUp, o.stuck, o.busy, o.documents]) assert.ok(part.box !== null && part.box.body <= part.box.height, JSON.stringify(part.box));
    // the page itself does not scroll at the top of the Overview
    assert.ok(o.scroll.content <= o.scroll.height + 1, `the Overview is ${o.scroll.content} px in a page of ${o.scroll.height}: it scrolls`);
    // the project's name is drawn once, by the head line
    assert.strictEqual(o.titles, 1);
    assert.strictEqual(o.title, "Miniblog");
    assert.deepStrictEqual(o.parts.slice(0, 2), ["your-turn", "work"]);
    // the long box scrolls by itself, and the page stays still
    api.tasksPageClick(`boxscroll:lately:${Math.floor((box.content - box.body) / 2)}`);
    await until("lately scrolled half way", () => last()!.overview!.lately.box!.scrolled > 0, 30_000);
    assert.ok(last()!.overview!.scroll.content <= last()!.overview!.scroll.height + 1, "the page did not scroll");
    assert.strictEqual(last()!.overview!.work.box!.scrolled, 0, "no other box moved");
    api.tasksPageClick("width:");
    api.tasksPageClick("height:");
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("a plan run in a terminal appears in your turn without a click, and a date three days ahead puts its unit in late · due soon", async function () {
    this.timeout(180_000);
    api.tasksPageClick("focus:");
    api.tasksPageClick("view:overview");
    await until("the project's Overview", () => last()!.view === "overview" && last()!.focus === null && last()!.overview?.title === "Miniblog", 60_000);
    const before = last()!.overview!.yourTurn.count!;
    plan("rename", top, true);
    await until("the plan is in your turn", () => last()!.overview?.yourTurn.count === before + 1, 60_000);
    assert.ok(last()!.overview!.yourTurn.rows.some((r) => r.text.includes("Rename Post.body to text")), JSON.stringify(last()!.overview!.yourTurn.rows));
    assert.ok(!last()!.overview!.parts.includes("due"), "no date: the part is not drawn");
    vnoc(["edit", likes, "--due", day(3)]);
    await until("late · due soon", () => last()!.overview?.parts.includes("due") === true && last()!.overview!.due.rows.length === 1, 60_000);
    assert.ok(last()!.overview!.due.rows[0].text.includes("Add likes"), JSON.stringify(last()!.overview!.due.rows));
    assert.ok(last()!.overview!.due.rows[0].text.includes("due soon"), JSON.stringify(last()!.overview!.due.rows));
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("a ? in the head of each box opens a card with the core's words for it, one card at a time; Esc closes it; no head draws a hint of its own; the page's ? is the legend still", async function () {
    this.timeout(120_000);
    api.tasksPageClick("view:overview");
    api.tasksPageClick("focus:");
    await until("the Overview at the top", () => last()!.view === "overview" && last()!.focus === null && last()!.overview !== null && last()!.overview!.parts.length >= 6, 60_000);
    const core = await overviewOf();
    const names: [string, keyof typeof core & ("your_turn" | "due" | "work" | "next_up" | "stuck" | "busy" | "lately" | "documents"), keyof NonNullable<Drawn["overview"]> & ("yourTurn" | "due" | "work" | "nextUp" | "stuck" | "busy" | "lately" | "documents")][] = [
      ["your-turn", "your_turn", "yourTurn"],
      ["due", "due", "due"],
      ["work", "work", "work"],
      ["next-up", "next_up", "nextUp"],
      ["stuck", "stuck", "stuck"],
      ["busy", "busy", "busy"],
      ["lately", "lately", "lately"],
      ["documents", "documents", "documents"],
    ];
    // every box that is drawn has its `?`, and no card is open; no head has a hint of its own
    const drawn = names.filter(([page]) => last()!.overview!.parts.includes(page));
    assert.ok(drawn.length >= 6, `the boxes drawn: ${last()!.overview!.parts.join()}`);
    for (const [page, , key] of drawn) assert.strictEqual(last()!.overview![key].help, "What this box shows", `${page} has its ?`);
    assert.strictEqual(last()!.overview!.helpOpen, null);
    assert.deepStrictEqual(last()!.overview!.hints, [], "no head draws a hint beside its name");
    // the words are the core's, whole, in every box
    for (const [, part] of names) assert.ok((core[part] as { about: string }).about.length > 40, `${part}: ${JSON.stringify((core[part] as { about: string }).about)}`);
    // a press opens that box's card, and no other
    for (const [page, part, key] of drawn) {
      api.tasksPageClick(`help:${page}`);
      await until(`the card of ${page}`, () => last()!.overview?.helpOpen === page && last()!.overview![key].about !== null, 30_000);
      const words = (core[part] as { about: string }).about;
      assert.strictEqual(last()!.overview![key].about, words, `${page}: the card says what the core says`);
      assert.deepStrictEqual(names.filter(([, , k]) => last()!.overview![k].about !== null).map(([p]) => p), [page], "one card is open");
      api.tasksPageClick(`help:${page}`);
      await until(`the card of ${page} closed`, () => last()!.overview?.helpOpen === null, 30_000);
    }
    // another box's press closes the first
    api.tasksPageClick("help:next-up");
    await until("next up", () => last()!.overview?.helpOpen === "next-up", 30_000);
    api.tasksPageClick("help:stuck");
    await until("stuck instead", () => last()!.overview?.helpOpen === "stuck" && last()!.overview!.nextUp.about === null, 30_000);
    assert.strictEqual(last()!.overview!.stuck.about, core.stuck.about);
    assert.strictEqual(last()!.overview!.stuck.empty, "nothing is stuck", "Miniblog has nothing stuck: its box is empty and its card still explains it");
    // Esc closes
    api.tasksPageClick("esc");
    await until("the card closed by Esc", () => last()!.overview?.helpOpen === null, 30_000);
    // the page's ? is the legend, and is unchanged
    api.tasksPageClick("legend");
    await until("the legend", () => last()!.legend === true, 30_000);
    api.tasksPageClick("legend");
    await until("the legend closed", () => last()!.legend === false, 30_000);
    // focused on likes: the words are the same
    api.tasksPageClick(`focus:${likes}`);
    await until("the Overview of likes", () => last()!.focus === likes && last()!.overview !== null && last()!.overview!.parts.includes("next-up"), 60_000);
    const inside = await overviewOf({ focus: likes });
    api.tasksPageClick("help:next-up");
    await until("next up of likes", () => last()!.overview?.helpOpen === "next-up", 30_000);
    assert.strictEqual(last()!.overview!.nextUp.about, inside.next_up.about);
    assert.strictEqual(inside.next_up.about, core.next_up.about, "the words do not depend on where you are");
    api.tasksPageClick("esc");
    await until("closed", () => last()!.overview?.helpOpen === null, 30_000);
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("the Order at likes has three columns and the longest chain of three leaves; a click on a leaf selects it and a click on the arrow into 1.2.1 names save_like", async function () {
    this.timeout(120_000);
    api.tasksPageClick("view:overview");
    api.tasksPageClick(`focus:${likes}`);
    api.tasksPageClick("key:4");
    await until("the Order of likes", () => last()!.view === "order" && last()!.order !== null && last()!.focus === likes && last()!.order!.lanes.length > 0, 60_000);
    const o = last()!.order!;
    const core = await api.request<TasksOrder>("vnoc/tasksOrder", { focus: likes });
    assert.deepStrictEqual(o.columns, ["now", "then", "after that"], "three columns, the core's words");
    assert.strictEqual(o.chain, "the longest chain: 3 leaves");
    assert.deepStrictEqual(o.lanes.map((l) => l.id), core.lanes.map((l) => l.id));
    // each leaf stands in the column the core gave it, and the page counted nothing
    const drawnColumns = o.lanes.flatMap((l) => l.leaves).map((l) => `${l.number}:${l.column}`);
    const coreColumns = core.lanes.flatMap((l) => l.leaves).map((l) => `${l.number}:${l.column}`);
    assert.deepStrictEqual(drawnColumns, coreColumns);
    assert.ok(drawnColumns.includes("1.1.1:0") && drawnColumns.includes("1.1.2:1") && drawnColumns.includes("1.2.2:2"), drawnColumns.join());
    const waited = o.lanes.flatMap((l) => l.leaves).find((l) => l.number === "1.1.2")!;
    assert.ok(waited.waited !== null && /waits? for it/.test(waited.waited), `1.1.2: ${waited.waited}`);
    // the longest chain is drawn stronger, an arrow of it dashed never
    assert.ok(o.arrows.length >= 4 && o.arrows.every((a) => a.byHand === a.dashed), JSON.stringify(o.arrows));
    assert.ok(o.arrows.some((a) => a.chain && a.strong) && o.arrows.every((a) => a.chain === a.strong));
    // a click on a leaf selects it, and the panel opens
    const rank = await idOfNumber("1.2.2");
    api.tasksPageClick(`row:${rank}`);
    await until("the leaf selected", () => last()!.selected === rank && last()!.panel === rank, 30_000);
    // a click on the arrow into 1.2.1 rings both its ends and names save_like
    const [save, like] = [await idOfNumber("1.1.2"), await idOfNumber("1.2.1")];
    api.tasksPageClick(`arrow:${save}:${like}`);
    await until("the arrow's reason", () => last()!.order?.picked !== null && last()!.order!.picked!.includes("save_like"), 30_000);
    assert.strictEqual(last()!.order!.picked, "1.2.1 reads `save_like`, which 1.1.2 creates");
    const ends = last()!.order!.lanes.flatMap((l) => l.leaves).filter((l) => l.ringed).map((l) => l.number);
    assert.deepStrictEqual(ends.sort(), ["1.1.2", "1.2.1"]);
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("a click on 1.1.2 brings its chain to the front and dims follows' leaves; a card is above every arrow; empty space and the same leaf again put all back", async function () {
    this.timeout(120_000);
    api.tasksPageClick("focus:");
    await until("the Order at the top", () => last()!.view === "order" && last()!.focus === null && last()!.order !== null && last()!.order!.lanes.length >= 2 && last()!.order!.chained === null, 60_000);
    // likes has six leaves, no more than the Order opens at first: its lane is open already (if it were folded, it is opened here to click a leaf of it, and folded again at the end)
    const likesLane = last()!.order!.lanes.find((l) => l.line.includes("Add likes"))!;
    const wasOpen = likesLane.open;
    if (!wasOpen) {
      api.tasksPageClick(`lane:${likesLane.id}`);
      await until("likes opened", () => last()!.order!.lanes.some((l) => l.leaves.some((x) => x.number === "1.1.2")), 60_000);
    }
    const quiet = last()!.order!;
    // the layers: every card above every arrow, and its paint covers what is under it; nothing is picked, nothing is dim
    assert.ok(quiet.layers.cards > quiet.layers.arrows, JSON.stringify(quiet.layers));
    assert.ok(quiet.lanes.flatMap((l) => l.leaves).every((l) => l.opaque && !l.dim && !l.picked), "every card is opaque, none is dim");
    assert.ok(quiet.arrows.every((a) => a.layer === "under" && !a.dim));
    const save = await idOfNumber("1.1.2");
    const core = await api.request<TasksOrder>("vnoc/tasksOrder", { leaf: save, open: [likesLane.id] });
    const asked = core.selection!;
    api.tasksPageClick(`chain:${save}`);
    await until("the chain of 1.1.2", () => last()!.order?.chained?.leaf === save && last()!.order!.chained!.leaves > 0, 60_000);
    const o = last()!.order!;
    // the chain is the core's, and the page drew what it was given: 1.1.1 before it, 1.2.1 after (1.1.3 writes into the same new file: that is no order)
    const numbers = (pick: (l: (typeof o.lanes)[number]["leaves"][number]) => boolean) => o.lanes.flatMap((l) => l.leaves).filter(pick).map((l) => l.number);
    assert.deepStrictEqual(numbers((l) => l.picked), ["1.1.1", "1.1.2", "1.2.1"]);
    assert.deepStrictEqual(o.lanes.flatMap((l) => l.leaves).filter((l) => l.picked).map((l) => l.id).sort(), [...asked.leaves].sort());
    assert.strictEqual(o.chained!.arrows, asked.arrows.length);
    assert.deepStrictEqual(o.arrows.filter((a) => a.picked).map((a) => `${a.from}:${a.to}`), asked.arrows.map((a) => `${a.from}:${a.to}`));
    // the rest is dim: follows' and the rename's leaves, and their arrows; none of them is in the chain. Of likes, the ones in no chain of 1.1.2: 1.1.3 and 1.2.2 (they wait for `Like` and for each other), and the router's
    const dim = numbers((l) => l.dim);
    assert.ok(dim.length > 0 && dim.every((n) => n !== null && (!n.startsWith("1.") || ["1.1.3", "1.2.2", "1.2.3"].includes(n))), `dim: ${dim.join()}`);
    assert.ok(["1.1.3", "1.2.2", "1.2.3"].every((n) => dim.includes(n)), "the leaves of likes that are in no chain of 1.1.2 are dim too");
    assert.ok(o.arrows.filter((a) => a.picked).every((a) => a.layer === "over" && a.strong && !a.dim), "the chain's arrows are strong, in the layer over the dim cards");
    assert.ok(o.arrows.filter((a) => !a.picked).every((a) => a.layer === "under" && !a.strong && a.dim), "the others stay under and dim, the longest chain's too");
    // the layers, bottom to top: every arrow · the cards · the chain's arrows · the chain's cards
    const layers = o.layers;
    assert.ok(layers.cards > layers.arrows && layers.pickedArrows! > layers.cards && layers.pickedCards! > layers.pickedArrows!, JSON.stringify([layers, o.lanes.flatMap((l) => l.leaves).map((l) => [l.number, l.picked, l.dim, l.z])]));
    assert.ok(o.lanes.flatMap((l) => l.leaves).every((l) => l.opaque), "a dim card is as opaque as the others: it dims what is in it");
    // the leaf is the page's selection too, and the panel opened
    await until("1.1.2 selected", () => last()!.selected === save, 30_000);
    // the same leaf again puts the chain back, and the selection stays
    api.tasksPageClick(`chain:${save}`);
    await until("the chain gone", () => last()!.order?.chained === null && last()!.order!.lanes.flatMap((l) => l.leaves).every((l) => !l.picked && !l.dim), 60_000);
    assert.strictEqual(last()!.selected, save);
    // a click on empty space does the same
    api.tasksPageClick(`chain:${save}`);
    await until("the chain again", () => last()!.order?.chained?.leaf === save && last()!.order!.chained!.leaves > 0, 60_000);
    api.tasksPageClick("chain:");
    await until("the chain gone by empty space", () => last()!.order?.chained === null && last()!.order!.lanes.flatMap((l) => l.leaves).every((l) => !l.picked && !l.dim), 60_000);
    // a click on the arrow into 1.2.1 brings the chain it is part of: the same, less what comes only through 1.1.3
    const like = await idOfNumber("1.2.1");
    api.tasksPageClick(`arrow:${save}:${like}`);
    await until("the chain of the arrow", () => last()!.order?.chained?.arrow?.to === like && last()!.order!.chained!.leaves > 0, 60_000);
    assert.deepStrictEqual(
      last()!.order!.lanes.flatMap((l) => l.leaves).filter((l) => l.picked).map((l) => l.number),
      ["1.1.1", "1.1.2", "1.2.1"],
    );
    // folded again if it was folded as the core first draws it, for the tests after this one
    if (!wasOpen) {
      api.tasksPageClick(`lane:${likesLane.id}`);
      await until("likes folded", () => last()!.order!.lanes.find((l) => l.id === likesLane.id)?.open === false, 60_000);
    }
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("the top of the plan of two hundred tasks draws its big units as bands and no card of theirs; opening one draws its parts; the lanes opened are kept after closing and opening the page", async function () {
    this.timeout(240_000);
    api.tasksPageClick("focus:");
    api.tasksPageClick("view:order");
    await until("the Order at the top", () => last()!.view === "order" && last()!.focus === null && last()!.order !== null && last()!.order!.lanes.length >= 7 && last()!.order!.chained === null, 60_000);
    const core = await api.request<TasksOrder>("vnoc/tasksOrder", {});
    const o = last()!.order!;
    // the page drew the lanes the core gave, open or folded as the core first said
    assert.deepStrictEqual(o.lanes.map((l) => [l.id, l.open, l.depth]), core.lanes.map((l) => [l.id, l.open, l.depth]));
    const bands = o.lanes.filter((l) => !l.open);
    assert.ok(bands.length >= 4, `${bands.length} folded`);
    assert.ok(bands.every((l) => l.leaves.length === 0 && l.band.length > 0 && l.summary !== null && /^\d+ leaves/.test(l.summary)), JSON.stringify(bands.map((l) => [l.line, l.summary, l.band])));
    assert.deepStrictEqual(bands.map((l) => l.summary), core.lanes.filter((l) => !l.open).map((l) => l.summary), "the core's words, as drawn");
    assert.ok(o.lanes.filter((l) => l.open).every((l) => l.summary === null && l.band.length === 0));
    assert.ok(o.size.includes(`${bands.length} folded`), o.size);
    // Miniblog's three units are open with their cards; not a card of a big unit is on the page
    const cards = o.lanes.flatMap((l) => l.leaves).length;
    assert.ok(cards <= 14, `${cards} cards`);
    assert.ok(o.arrows.length < 40, `${o.arrows.length} arrows for a plan of 230 leaves`);
    // an arrow with a band for an end says how many needs it stands for
    const many = o.arrows.filter((a) => a.fromBand || a.toBand);
    assert.ok(many.length > 0 && many.every((a) => a.countWords === null || a.countWords === `${a.count} needs`), JSON.stringify(many.map((a) => [a.count, a.countWords])));
    // a click on the ▸ of a folded unit opens it: its parts are lanes under it, the small one open and the big ones folded
    // the first big unit (likes has six leaves and is open): its parts are all small
    const bigId = core.lanes.find((l) => !l.open && l.size >= 50)!.id;
    const unit = bands.find((l) => l.id === bigId)!;
    api.tasksPageClick(`lane:${unit.id}`);
    await until("the unit opened", () => last()!.order!.lanes.find((l) => l.id === unit.id)?.open === true && last()!.order!.lanes.some((l) => l.depth === 1), 60_000);
    const opened = last()!.order!;
    const asked = await api.request<TasksOrder>("vnoc/tasksOrder", { open: [unit.id] });
    assert.deepStrictEqual(opened.lanes.map((l) => [l.id, l.open, l.depth]), asked.lanes.map((l) => [l.id, l.open, l.depth]), "what the core says to the same ask");
    const parts = opened.lanes.filter((l) => l.depth === 1);
    assert.ok(parts.length >= 2 && parts.some((l) => l.open && l.leaves.length > 0) && parts.some((l) => !l.open && l.summary !== null), JSON.stringify(parts.map((l) => [l.line, l.open])));
    assert.strictEqual(opened.lanes.find((l) => l.id === unit.id)!.leaves.length, 0, "its leaves are in its parts");
    assert.ok(opened.arrows.length < 60, `${opened.arrows.length} arrows`);
    // the chain is over every need: the head's is the same folded or not
    assert.strictEqual(opened.chain, o.chain);
    // kept for the workspace: the page closed and opened again has the unit open
    await until("kept", () => (api.tasksPageKept()?.order?.[""]?.open ?? []).includes(unit.id), 30_000);
    const noted = api.tasksPageDrawn().length;
    api.tasksPageClose();
    await until("the page closed", () => !api.tasksPageIsOpen(), 30_000);
    await vscode.commands.executeCommand("vnoc.openTasks");
    await until("the Order again, with the unit open", () => api.tasksPageDrawn().length > noted && last()!.view === "order" && last()!.order?.lanes.find((l) => l.id === unit.id)?.open === true && last()!.order!.lanes.some((l) => l.depth === 1), 90_000);
    // fold it again by hand: it is a band as it was
    api.tasksPageClick(`lane:${unit.id}`);
    await until("the unit folded", () => last()!.order!.lanes.find((l) => l.id === unit.id)?.open === false && !last()!.order!.lanes.some((l) => l.depth === 1), 60_000);
    // the head's buttons: fold all folds every lane, open all opens them at every level
    api.tasksPageClick("lanes:open");
    await until("open all", () => last()!.order!.lanes.every((l) => l.open) && last()!.order!.lanes.some((l) => l.depth === 1), 120_000);
    assert.ok(last()!.order!.lanes.flatMap((l) => l.leaves).length >= 200, "every card is drawn");
    api.tasksPageClick("lanes:fold");
    await until("fold all", () => last()!.order!.lanes.length >= 7 && last()!.order!.lanes.every((l) => !l.open && l.depth === 0), 60_000);
    // back to how it opens: Miniblog's units open, the big ones folded
    for (const lane of core.lanes.filter((l) => l.depth === 0 && l.size <= 6)) api.tasksPageClick(`lane:${lane.id}`);
    await until("as it first opens", () => last()!.order!.lanes.filter((l) => l.open).length === 3, 60_000);
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("a need by hand is drawn dashed between two lanes, and a plan run in a terminal moves the Order without a click", async function () {
    this.timeout(120_000);
    api.tasksPageClick("focus:");
    await until("the Order at the top", () => last()!.view === "order" && last()!.focus === null && last()!.order !== null && last()!.order!.lanes.length >= 2, 60_000);
    // between follows and the rename (by now the lane of its number is the last: the big plan of the test before is in the store): both lanes are open as the Order first draws them
    const renameLeaf = last()!.order!.lanes.find((l) => l.line.includes("Rename Post.body to text"))!.leaves[0];
    const [giver, holder] = [await idOfNumber("2.1"), renameLeaf.id];
    vnoc(["need", holder, "--on", giver, "--why", "not before follows"]);
    await until("the arrow by hand", () => last()!.order!.arrows.some((a) => a.from === giver && a.to === holder), 60_000);
    const arrow = last()!.order!.arrows.find((a) => a.from === giver && a.to === holder)!;
    assert.deepStrictEqual([arrow.byHand, arrow.dashed, arrow.between], [true, true, true], "by hand: dashed; between two lanes: drawn in full");
    api.tasksPageClick(`arrow:${giver}:${holder}`);
    await until("its reason", () => last()!.order!.picked === `${renameLeaf.number} by hand: not before follows`, 30_000);
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("the Backlog: three ideas below the line in order, one dragged to the top ranks first, Plan it copies its line, an idea is added below the line", async function () {
    this.timeout(180_000);
    const add = async (title: string, about?: string) => {
      const done = await api.request<{ ok: boolean; text: string }>("vnoc/tasksDo", about === undefined ? { verb: "add", id: top, title } : { verb: "add", id: "", title, about });
      assert.ok(done.ok, done.text);
    };
    await add("Comments can be edited");
    await add("Tags on a post", "blog/models/tag.py");
    await add("Move the store to SQLite", "blog/store");
    api.tasksPageClick("view:backlog");
    const lines = (): string[] => last()?.backlog?.lists[0]?.sections.find((s) => s.key === "next")?.rows.map((r) => r.line) ?? [];
    await until("the Backlog with three ideas", () => last()!.view === "backlog" && lines().length === 3, 60_000);
    const b = last()!.backlog!;
    const sections = b.lists[0].sections;
    // above the line: the plan in work and the plans that wait for your yes; the line is over NEXT
    assert.deepStrictEqual(sections.map((s) => s.key), ["in_work", "proposed", "next"]);
    assert.deepStrictEqual(sections.map((s) => s.lineAbove), [false, false, true]);
    assert.strictEqual(sections[0].rows[0].line, "Add likes", "the plan in work comes first (the units of the 200-task plan are in work too)");
    assert.ok(sections[1].rows.some((r) => r.line === "Follow users") && sections[1].rows.some((r) => r.line === "Rename Post.body to text"), JSON.stringify(sections[1].rows));
    assert.deepStrictEqual(lines(), ["Comments can be edited", "Tags on a post", "Move the store to SQLite"]);
    const next = sections[2];
    assert.deepStrictEqual(next.rows.map((r) => r.rank), [1, 2, 3]);
    assert.ok(next.rows.every((r) => r.words === "not planned" && r.planIt && r.draggable), JSON.stringify(next.rows));
    assert.deepStrictEqual(next.rows[1].about, ["blog/models/tag.py"]);
    assert.strictEqual(b.lists[0].add, true, "+ Add an idea… is drawn");
    const core = await api.request<TasksBacklog>("vnoc/tasksBacklog", {});
    assert.deepStrictEqual(next.rows.map((r) => r.id), core.lists[0].sections.find((s) => s.key === "next")!.rows.map((r) => r.id));
    // the third dragged to the top: the drop is the core's `move`, and the page draws the new order
    const [first, third] = [next.rows[0].id, next.rows[2].id];
    api.tasksPageClick(`moveidea:${third}:before:${first}`);
    await until("the third ranked first", () => lines()[0] === "Move the store to SQLite", 60_000);
    assert.deepStrictEqual(lines(), ["Move the store to SQLite", "Comments can be edited", "Tags on a post"]);
    assert.deepStrictEqual(last()!.backlog!.lists[0].sections[2].rows.map((r) => r.rank), [1, 2, 3]);
    const moved = await api.request<TasksBacklog>("vnoc/tasksBacklog", {});
    assert.deepStrictEqual(moved.lists[0].sections.find((s) => s.key === "next")!.rows.map((r) => r.line), lines(), "the core ranks as the page draws");
    // Plan it ▶ puts the core's line on the clipboard
    const tags = last()!.backlog!.lists[0].sections[2].rows[2].id;
    api.tasksPageClick(`plan:${tags}`);
    const want = `Plan task ${tags} as tasks: run \`vnoc guide task\`, then \`vnoc task show ${tags}\``;
    await until("the line copied", () => last()!.backlog?.copied === want, 30_000);
    assert.strictEqual(await vscode.env.clipboard.readText(), want);
    // + Add an idea… asks for the idea in the input box and adds a draft below the line
    api.answerTaskInputs(["Export a blog as a zip"]);
    api.tasksPageClick(`idea:${top}`);
    await until("the idea below the line", () => lines().length === 4, 60_000);
    assert.strictEqual(lines()[3], "Export a blog as a zip", "at the bottom of NEXT");
    api.answerTaskInputs(null);
    // the Overview's line of drafts counts the ideas and goes to the Backlog
    api.tasksPageClick("view:overview");
    await until("the Overview's drafts line", () => last()!.overview?.drafts === "▸ 4 drafts, not planned yet" || (last()!.overview?.drafts ?? "").includes("4 drafts"), 60_000);
    api.tasksPageClick("drafts:backlog");
    await until("the Backlog from the drafts' line", () => last()!.view === "backlog" && lines().length === 4, 60_000);
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("a leaf has no backlog, a task with tasks under it has its own, and the views are kept for the workspace", async function () {
    this.timeout(60_000);
    const leaf = await idOfNumber("1.1.2");
    api.tasksPageClick(`focus:${leaf}`);
    await until("the Backlog of a leaf", () => last()!.view === "backlog" && last()!.focus === leaf && last()!.backlog?.empty !== null, 60_000);
    assert.ok(last()!.backlog!.empty!.includes("a leaf has no ideas"), String(last()!.backlog!.empty));
    api.tasksPageClick("focus:");
    api.tasksPageClick("key:4");
    await until("kept", () => api.tasksPageKept()?.view === "order", 30_000);
    api.tasksPageClick("view:overview");
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("the Board, read only: the unit is a card in the column its leaves roll up to, the proposed line has Approve and approving moves the unit without a click more; focused on likes with leaves each leaf is in its column; a hovered card lights the cards that meet it; the view and `cards · leaves` are kept", async function () {
    this.timeout(240_000);
    // a few states written by hand, as `crates/vnoc/tests/common/tasks.rs` writes them (the work verbs are not built): 1.2.3 done (it registers the router and waits for nothing), 1.1.1 in review with its finish, 1.1.2 doing with a claim; then the store's rev moves, as a writer moves it
    const [registered, like, save] = [await idOfNumber("1.2.3"), await idOfNumber("1.1.1"), await idOfNumber("1.1.2")];
    const store = path.join(workspace(), ".git", "vnoc", "tasks");
    const patch = (id: string, f: (text: string) => string) => {
      const file = path.join(store, "tasks", id, "task.toml");
      fs.writeFileSync(file, f(fs.readFileSync(file, "utf8")));
    };
    const state = (id: string, to: string) => patch(id, (t) => (/^state = /m.test(t) ? t.replace(/^state = .*$/m, `state = "${to}"`) : `state = "${to}"\n${t}`));
    state(registered, "done");
    state(like, "review");
    fs.appendFileSync(path.join(store, "tasks", like, "log.jsonl"), `${JSON.stringify({ type: "finish", id: "e2", by: "claude-A", at: "2026-12-01T11:00:00Z", round: 1, changed: "Like holds user_id and post_id", check: { command: "pytest", exit: 0, tail: "13 passed" } })}\n`);
    state(save, "doing");
    patch(save, (t) => `${t}\n[claim]\nwho = "claude-A"\nworktree = "/work/likes"\nbranch = "likes"\nsince = 2026-12-01T10:00:00Z\n`);
    const rev = path.join(store, "rev");
    fs.writeFileSync(rev, `${Number(fs.readFileSync(rev, "utf8").trim()) + 1}\n`);
    // the rename is a plan an agent wrote and nobody approved (the test of *Your turn* made it): its leaf 3.2.4 changes `rank_posts`, which `1.2.2` changes
    const renamed = (await list({})).groups.flatMap((g) => g.rows).find((r) => r.line === "Rename Post.body to text")!;
    const [rename, at] = [renamed.id, renamed.number!];

    api.tasksPageClick("focus:");
    api.tasksPageClick("view:board");
    const ids = (d: Drawn) => d.board!.lanes.flatMap((l) => l.cells).flatMap((c) => c.cards).map((c) => `${c.column}:${c.number}`);
    const coreIds = (b: TasksBoard) => b.lanes.flatMap((l) => l.cells).flatMap((c) => c.cards).map((c) => `${c.column}:${c.number}`);
    try {
      await until("the Board at the top", () => last()!.view === "board" && last()!.board !== null && last()!.board!.proposed.some((p) => p.id === rename), 60_000);
    } catch (e) {
      const now = last()!;
      throw new Error(`${(e as Error).message}: the view ${now.view}, focus ${now.focus}, the Board ${JSON.stringify(now.board)?.slice(0, 1500)}, the rename ${rename}, the core's Board ${JSON.stringify(await api.request<TasksBoard>("vnoc/tasksBoard", {})).slice(0, 800)}`);
    }
    let core = await api.request<TasksBoard>("vnoc/tasksBoard", {});
    let b = last()!.board!;
    // the five columns, as the core says them, the two that are yours tinted, and no card can be dragged
    assert.deepStrictEqual(b.columns.map((c) => [c.key, c.title, c.count, c.yours]), core.columns.map((c) => [c.key, c.title, c.count, c.yours]));
    assert.deepStrictEqual(b.columns.map((c) => c.key), ["todo", "doing", "needs-you", "review", "done"]);
    assert.deepStrictEqual(b.columns.map((c) => c.tinted), [false, false, true, true, false], "Needs you and Review are tinted");
    assert.strictEqual(b.draggable, 0, "a card does not move");
    assert.deepStrictEqual(ids(last()!), coreIds(core), "each card is in the column the core put it in");
    // *Add likes* has a leaf in review: its card is in *Review*; the unit that waits for your yes is a line, not a card
    assert.ok(ids(last()!).includes("review:1"), ids(last()!).join());
    assert.ok(!ids(last()!).some((i) => i.endsWith(`:${at}`) || i.endsWith(":2")), "a proposed unit is no card");
    assert.ok(b.proposed.some((p) => p.id === rename && p.approve && p.words.startsWith("proposed by ")), JSON.stringify(b.proposed));
    // *Approve* is the host's button: the unit leaves the line and is a card, with nothing more clicked
    api.answerTaskMessages([undefined]);
    api.tasksPageClick(`approve:${rename}`);
    await until("the rename a card", () => !last()!.board!.proposed.some((p) => p.id === rename) && ids(last()!).some((i) => i.endsWith(`:${at}`)), 60_000);
    api.answerTaskMessages(null);
    assert.ok(["todo", "doing"].includes(ids(last()!).find((i) => i.endsWith(`:${at}`))!.split(":")[0]), "approved, it is work to be done");

    // focused on likes, with leaves: each leaf in its column
    api.tasksPageClick(`focus:${likes}`);
    api.tasksPageClick("boardshow:leaves");
    await until("the leaves of likes", () => last()!.board?.show === "leaves" && last()!.focus === likes && (last()!.board?.lanes.length ?? 0) === 2, 60_000);
    core = await api.request<TasksBoard>("vnoc/tasksBoard", { focus: likes, show: "leaves" });
    assert.deepStrictEqual(ids(last()!), coreIds(core));
    assert.deepStrictEqual(core.lanes.map((l) => l.head!.line), ["Store likes", "Show them"], "a lane for each part, as the core has them");
    assert.ok(last()!.board!.lanes.every((l, i) => l.head !== null && l.head.includes(core.lanes[i].head!.line)), JSON.stringify(last()!.board!.lanes.map((l) => l.head)));
    for (const [number, column] of [["1.2.3", "done"], ["1.1.1", "review"], ["1.1.2", "doing"], ["1.1.3", "todo"], ["1.2.1", "todo"], ["1.2.2", "todo"]]) assert.ok(ids(last()!).includes(`${column}:${number}`), `${number} is in ${column}: ${ids(last()!).join()}`);
    const waiting = last()!.board!.lanes.flatMap((l) => l.cells).flatMap((c) => c.cards).find((c) => c.number === "1.2.1")!;
    assert.ok(waiting.dim && waiting.right === "needs 1.1.2", `a waiting card is dim and says what it waits for: ${JSON.stringify(waiting)}`);

    // at the top with leaves: hovering 1.2.2 lights the rename's leaf 3.2.4, which changes `rank_posts`; nothing else
    api.tasksPageClick("focus:");
    await until("the leaves at the top", () => last()!.focus === null && last()!.board?.show === "leaves" && ids(last()!).some((i) => i.endsWith(`:${at}.2.4`)), 60_000);
    const rank = last()!.board!.lanes.flatMap((l) => l.cells).flatMap((c) => c.cards).find((c) => c.number === "1.2.2")!;
    const meeting = last()!.board!.lanes.flatMap((l) => l.cells).flatMap((c) => c.cards).find((c) => c.number === `${at}.2.4`)!;
    assert.deepStrictEqual(rank.meets, [meeting.id], `the core says 1.2.2 meets ${at}.2.4`);
    api.tasksPageClick(`hover:${rank.id}`);
    await until("the rename's leaf lit", () => last()!.board!.hovered === rank.id && last()!.board!.lit.length === 1, 30_000);
    assert.deepStrictEqual(last()!.board!.lit, [meeting.id]);
    api.tasksPageClick(`hover:${registered}`);
    await until("nothing lit for a card that meets none", () => last()!.board!.hovered === registered && last()!.board!.lit.length === 0, 30_000);
    api.tasksPageClick("hover:");
    await until("let go", () => last()!.board!.hovered === null && last()!.board!.lit.length === 0, 30_000);

    // kept for the workspace: the view and `cards · leaves`, after closing and opening the page
    await until("kept", () => api.tasksPageKept()?.view === "board" && api.tasksPageKept()?.board === "leaves", 30_000);
    api.tasksPageClose();
    await until("closed", () => !api.tasksPageIsOpen());
    const before = api.tasksPageDrawn().length;
    await vscode.commands.executeCommand("vnoc.openTasks");
    await until("the Board again", () => api.tasksPageDrawn().length > before && last()!.view === "board" && last()!.board?.show === "leaves", 60_000);
    api.tasksPageClick("boardshow:cards");
    await until("cards", () => last()!.board?.show === "cards" && api.tasksPageKept()?.board === "cards", 30_000);
    api.tasksPageClick("view:overview");
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  // last: a reload of the webviews is not a state any other test starts from
  test("the focus is kept across a reload: the tree and the page start again on it", async function () {
    this.timeout(120_000);
    const tree = () => api.tasksDrawn().at(-1)!;
    await vscode.commands.executeCommand("vnoc.openTasks");
    api.tasksClick("filter:all");
    api.tasksClick(`focusrow:${likes}`);
    await until("both under Add likes", () => tree().crumbs.join(" › ") === "Miniblog › 1 Add likes" && last()!.focus === likes, 30_000);
    const [drawn, paged] = [api.tasksDrawn().length, api.tasksPageDrawn().length];
    await vscode.commands.executeCommand("workbench.action.webview.reloadWebviewAction");
    await until("the focus kept", () => api.tasksDrawn().length > drawn && tree().crumbs.join(" › ") === "Miniblog › 1 Add likes" && tree().rows.filter((r) => r.depth === 0).map((r) => r.line).join() === "Store likes,Show them" && api.tasksPageDrawn().length > paged && last()!.focus === likes, 60_000);
    api.tasksClick("focusclear");
    await until("cleared", () => tree().crumbs.length === 0 && last()!.focus === null, 30_000);
  });
});
