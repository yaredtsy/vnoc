import * as assert from "assert";
import { spawnSync } from "child_process";
import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";

import type { Notes, StructureResult } from "@vnoc/shared/messages";
import type { TasksTree } from "@vnoc/shared/tasks.ts";
import { guarded, soft, until } from "./util";

// The TASKS tree in a real window, on Miniblog (docs/29-tasks/build/05 TK22; `runTest.ts` gives this suite a window of its own, a copy of `crates/vnoc/tests/fixtures/miniblog` made a git repository). The plan
// is made by the built `vnoc task plan` on the fixture's `miniblog-plan/`, in another process, as a terminal would. The suite cannot see the page, so it reads what the section posts (`tasksDrawn`) and
// presses through the host (`tasksClick`: it cannot click in a webview).

type Drawn = Extract<Notes, { type: "tasksDrawn" }>;
interface Api {
  structure(): Promise<StructureResult>;
  tasksDrawn(): Drawn[];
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

/** `vnoc task <args>` in the workspace, as a terminal runs it: the built binary and the Python driver the window's core reads the code with. */
function vnoc(args: string[], input = ""): string {
  const driver = api.cli.driverPaths().find((p) => p.includes("python"));
  const run = spawnSync(api.cli.binaryPath()!, ["--driver", driver!, "task", ...args, "--as", "you"], { cwd: workspace(), encoding: "utf8", input, timeout: 60_000, env: { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" } });
  assert.strictEqual(run.status, 0, `vnoc task ${args.join(" ")}: ${run.stderr}${run.stdout}`);
  return run.stdout;
}

/** Plans one file of the fixture under the project's top task (`TOP` in the file is its id; the top itself has none). Gives the id of the first task it made. */
function plan(file: string, top?: string): string {
  const body = planFile(`${file}.toml`).replaceAll('"TOP"', `"${top ?? ""}"`);
  return JSON.parse(vnoc(["plan", "--file", "-", "--json"], body)).answer.tasks[0].id;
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
    plan("follows", top);
    await until("the units", () => lines(last(), 0).length === 2, 30_000);
    assert.deepStrictEqual(lines(last(), 0), ["Add likes", "Follow users"]);
    assert.strictEqual(last()!.folded, false, "a plan that appears unfolds the section");
    assert.ok(last()!.rows.every((r) => r.depth === 0 && r.open === false), "every unit is folded");
    assert.deepStrictEqual(last()!.rows.map((r) => r.number), ["1", "2"]);
    assert.strictEqual(last()!.empty, null);
    assert.strictEqual((await api.structure()).revision, revision, "a plan is not the index changing");
  });

  test("unfolding likes shows 1.0, 1.1 and 1.2, and unfolding 1.1 its leaves, each with its number and its line", async () => {
    api.tasksClick(`open:${await idOf("Add likes")}`);
    await until("the parts of likes", () => lines(last(), 1).length === 3);
    assert.deepStrictEqual(last()!.rows.filter((r) => r.depth === 1).map((r) => [r.number, r.line]), [["1.0", "new folders and files"], ["1.1", "Store likes"], ["1.2", "Show them"]]);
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

  test("a click on a row selects its task: the host holds it and the row says so", async () => {
    const save = await idOf("save_like");
    api.tasksClick(`row:${save}`);
    await until("the host to hold the task", () => api.taskSelected() === save);
    await until("the row to be selected", () => last()?.selected === save && last()!.rows.find((r) => r.id === save)?.selected === true);
    assert.deepStrictEqual(api.webviewErrors(), [], "no page showed an error");
  });
});
