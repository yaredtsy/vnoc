import * as assert from "assert";
import { spawnSync } from "child_process";
import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";

import type { Notes } from "@vnoc/shared/messages";
import type { TaskButton, TasksTree, TasksTrash } from "@vnoc/shared/tasks.ts";
import { guarded, soft, until, waitFor } from "./util";

// Making and changing tasks on screen, in a real window, on Miniblog with its three plans nobody approved (docs/29-tasks/build/05 TK24a; `runTest.ts` gives this suite a window of its own, as it does `turn`).
// The suite cannot click in a webview, type in an input box or pick in a quick pick: it presses through the host (`tasksClick`: the page's own handlers, which draw a control only where the core's `allows` has
// the edit) and answers each question through the queues of the api (`answerTaskChoices`, `answerTaskInputs`, `answerTaskMessages`). The plan's editor tab is a real document: the suite types in it and saves it.

type Drawn = Extract<Notes, { type: "tasksDrawn" }>;
type PanelDrawn = Extract<Notes, { type: "taskDrawn" }>;
interface Said {
  level: "info" | "warn" | "error";
  text: string;
  buttons: string[];
}
interface Api {
  tasksDrawn(): Drawn[];
  taskDrawn(): PanelDrawn[];
  tasksClick(what: string): void;
  taskMessages(): Said[];
  answerTaskMessages(answers: (string | undefined)[] | null): void;
  answerTaskInputs(answers: (string | undefined)[] | null): void;
  answerTaskChoices(answers: (string | undefined)[] | null): void;
  taskDo(id: string, button: TaskButton): Promise<void>;
  sidebarOpen(): boolean;
  cli: { binaryPath(): string | undefined; driverPaths(): string[] };
  request<T>(method: string, params?: object): Promise<T>;
}
let api: Api;

const suiteSetup = (fn: (this: Mocha.Context) => unknown) => globalThis.suiteSetup(soft(fn));

const workspace = () => vscode.workspace.workspaceFolders![0].uri.fsPath;
const planFile = (name: string) => fs.readFileSync(path.join(vscode.extensions.getExtension("vnoc.vnoc")!.extensionPath, "..", "crates/vnoc/tests/fixtures/miniblog-plan", name), "utf8");

/** `vnoc task <args>` in the workspace, as a terminal runs it: yours, or an agent's. */
function vnoc(args: string[], input = "", agent = false): string {
  const driver = api.cli.driverPaths().find((p) => p.includes("python"));
  const as = agent ? [] : ["--as", "you"];
  const env: NodeJS.ProcessEnv = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
  for (const name of ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "AI_AGENT", "VNOC_AGENT"]) delete env[name];
  if (agent) Object.assign(env, { CLAUDECODE: "1", CLAUDE_CODE_SESSION_ID: "the-suite" });
  const run = spawnSync(api.cli.binaryPath()!, ["--driver", driver!, "task", ...args, ...as], { cwd: workspace(), encoding: "utf8", input, timeout: 60_000, env });
  assert.strictEqual(run.status, 0, `vnoc task ${args.join(" ")}: ${run.stderr}${run.stdout}`);
  return run.stdout;
}

function plan(body: string, top?: string, agent = false): string {
  return JSON.parse(vnoc(["plan", "--file", "-", "--json"], body.replaceAll('"TOP"', `"${top ?? ""}"`), agent)).answer.tasks[0].id;
}

const last = (): Drawn | undefined => api.tasksDrawn().at(-1);
const lastPanel = (): PanelDrawn | undefined => api.taskDrawn().at(-1);
const tree = () => api.request<TasksTree>("vnoc/tasks");
const rowOf = async (line: string) => {
  const row = (await tree()).rows.find((r) => r.line === line);
  assert.ok(row, `the core has no row ${line}`);
  return row;
};
const said = () => api.taskMessages();
/** Selects a task as a click on its row does, and waits for its panel to be drawn. */
async function open(id: string, line: string): Promise<void> {
  api.tasksClick(`row:${id}`);
  await until(`the panel of ${line}`, () => lastPanel()?.id === id && lastPanel()!.head?.line === line, 30_000);
}
/** What the window said since `count` messages: waits for the next one. */
async function nextSaid(count: number, what: string): Promise<Said> {
  await until(what, () => said().length > count, 30_000);
  return said()[count];
}

/** A unit with a removal after the leaves that name the node it removes. */
const RETIRE = `
[[task]]
key = "retire"
title = "Retire rank_posts"
description = "rank_posts goes: the feed does not rank by length any more"
unit = true
under = "TOP"

[[task]]
key = "feed"
under = "retire"
changes = "blog/feed.py::build_feed"
description = "build the feed without ranking by length"

[[task]]
key = "file"
under = "retire"
changes = "tests/test_feed.py"
description = "the test file stops importing rank_posts"

[[task]]
key = "test"
under = "retire"
changes = "tests/test_feed.py::test_rank_posts"
description = "the test stops calling rank_posts"

[[task]]
key = "removal"
under = "retire"
removes = "blog/feed.py::rank_posts"
description = "nothing ranks posts by length any more"
`;

/** The project's task, the one the three plans hang under. */
let top = "";

suiteSetup(async function () {
  this.timeout(120_000);
  api = guarded(await vscode.extensions.getExtension("vnoc.vnoc")!.activate());
  await vscode.commands.executeCommand("vnoc.structure.focus");
  await until("the STRUCTURE page to exist", () => api.sidebarOpen(), 30_000);
  await until("the TASKS section to draw", () => api.tasksDrawn().length > 0, 30_000);
  api.answerTaskMessages([]);
  // the three plans of `pnpm tasks:try`: the project's task by you, then likes, follows and rename by an agent
  top = plan(planFile("miniblog.toml"));
  for (const file of ["likes", "follows", "rename"]) plan(planFile(`${file}.toml`), top, true);
  await until("the three plans", () => last()?.yourTurn === 3, 30_000);
  // unfold the unit of likes and its two parts: their rows are what the tests press
  api.tasksClick(`open:${(await rowOf("Add likes")).id}`);
  await until("1.1 and 1.2 drawn", () => ["Store likes", "Show them"].every((line) => last()!.rows.some((r) => r.line === line)), 30_000);
  api.tasksClick(`open:${(await rowOf("Store likes")).id}`);
  api.tasksClick(`open:${(await rowOf("Show them")).id}`);
  await until("the leaves drawn", () => last()!.rows.some((r) => r.number === "1.1.1") && last()!.rows.some((r) => r.number === "1.2.1"), 30_000);
});

suite("add a task", () => {
  test("+ on 1.1 Store likes adds a leaf that creates unlike, with its description: a row under 1.1 with its number, in the state add gives it", async function () {
    this.timeout(90_000);
    const store = await rowOf("Store likes");
    assert.ok(last()!.rows.find((r) => r.id === store.id)!.controls.includes("add"), "a part has the +");
    const before = said().length;
    api.answerTaskChoices(["leaf", "creates", "function"]);
    api.answerTaskInputs(["blog/store/likes.py::unlike", "undo a like: take a user's mark off a post"]);
    api.tasksClick(`add:${store.id}`);
    const answer = await nextSaid(before, "the answer of add");
    assert.strictEqual(answer.level, "info");
    assert.ok(answer.text.startsWith("planned: "), answer.text);
    await until("the row", () => last()!.rows.some((r) => r.line === "unlike"), 30_000);
    const unlike = await rowOf("unlike");
    assert.strictEqual(unlike.parent, store.id);
    assert.strictEqual(unlike.number, "1.1.4");
    assert.notStrictEqual(unlike.state, "proposed", "by you, so the state add gives it: your plan is your approval (model/01 §2)");
    await open(unlike.id, "unlike");
    assert.ok(lastPanel()!.log.some((e) => e.by === "you" && e.kind === "made"), "the log says by you");
    assert.strictEqual(lastPanel()!.sections!.description, "undo a like: take a user's mark off a post");
    assert.strictEqual(lastPanel()!.sections!.descriptionFrom, null, "its own");
    assert.strictEqual(lastPanel()!.sections!.touches[0].why, null, "a write has no why");
  });

  test("a part with a title only is added the same way: a draft under 1.2", async function () {
    this.timeout(90_000);
    const show = await rowOf("Show them");
    const before = said().length;
    api.answerTaskChoices(["part"]);
    api.answerTaskInputs(["Rate limits"]);
    api.tasksClick(`add:${show.id}`);
    assert.strictEqual((await nextSaid(before, "the answer of add")).level, "info");
    await until("the row", () => last()!.rows.some((r) => r.line === "Rate limits"), 30_000);
    const part = await rowOf("Rate limits");
    assert.deepStrictEqual([part.parent, part.mark], [show.id, "◌"]);
  });

  test("a description left empty is refused with the rule, and nothing is written", async function () {
    this.timeout(60_000);
    const store = await rowOf("Store likes");
    const rev = (await tree()).rev;
    const before = said().length;
    api.answerTaskChoices(["leaf", "creates", "function"]);
    api.answerTaskInputs(["blog/store/likes.py::unlike_all", ""]);
    api.tasksClick(`add:${store.id}`);
    const answer = await nextSaid(before, "the refusal");
    assert.strictEqual(answer.level, "error");
    assert.ok(answer.text.includes("the description: it is empty"), answer.text);
    assert.strictEqual((await tree()).rev, rev, "nothing was written");
  });

  test("Escape at a question writes nothing and says nothing", async function () {
    this.timeout(60_000);
    const store = await rowOf("Store likes");
    const rev = (await tree()).rev;
    const before = said().length;
    api.answerTaskChoices(["leaf", undefined]);
    api.tasksClick(`add:${store.id}`);
    await new Promise((resolve) => setTimeout(resolve, 1500));
    assert.strictEqual(said().length, before);
    assert.strictEqual((await tree()).rev, rev);
  });
});

suite("edit a task", () => {
  test("the title of 1.2 edited in the panel is the row's new line", async function () {
    this.timeout(60_000);
    const show = await rowOf("Show them");
    await open(show.id, "Show them");
    assert.deepStrictEqual(lastPanel()!.controls, ["title", "description", "plan", "rules"], "a part has a title, a description, a plan and rules to edit, and no why: it reads nothing");
    api.tasksClick("title:Show the counts");
    await until("the new line", () => last()!.rows.some((r) => r.line === "Show the counts") && lastPanel()!.head?.line === "Show the counts", 30_000);
    assert.strictEqual(lastPanel()!.title, "Show the counts");
  });

  test("a leaf with none of its own has its part's, from above; typed in place it becomes its own", async function () {
    this.timeout(60_000);
    const like = (await tree()).rows.find((r) => r.number === "1.1.1")!;
    await open(like.id, like.line);
    assert.ok(lastPanel()!.controls.includes("description"));
    assert.strictEqual(lastPanel()!.sections!.description, "where a like lives, and how it is counted");
    assert.strictEqual(lastPanel()!.sections!.descriptionFrom, "Store likes", "the part above says it");
    api.tasksClick("description:one user's one mark on one post, kept once");
    await until("the new description", () => lastPanel()!.sections?.description === "one user's one mark on one post, kept once", 30_000);
    assert.strictEqual(lastPanel()!.sections!.descriptionFrom, null, "now its own");
    assert.ok(lastPanel()!.log.some((e) => e.by === "you" && e.kind === "note"), "a note by you says what it was");
  });

  test("the why of a read edited in place is in the panel, and the log has the record", async function () {
    this.timeout(60_000);
    const like = (await tree()).rows.find((r) => r.number === "1.1.1")!;
    await open(like.id, like.line);
    assert.ok(lastPanel()!.controls.includes("why"), "the leaf reads a node");
    // the n-th read the core lets be edited: the first, since a write has no why
    api.tasksClick("why:0:a like points at a post by its id, and nothing else");
    await until("the new why", () => lastPanel()!.sections?.touches.find((t) => t.role === "reads")?.why === "a like points at a post by its id, and nothing else", 30_000);
    assert.ok(lastPanel()!.sections!.touches.filter((t) => t.role !== "reads" && t.depth === 0).every((t) => t.why === null && !t.edit), "no write has a why to edit");
    assert.ok(lastPanel()!.log.some((e) => e.by === "you" && e.kind === "touch"), "a touch record by you");
  });

  test("the plan of likes edited in its editor tab and saved: the panel's PLAN shows it, and its log has the record", async function () {
    this.timeout(90_000);
    const likes = (await rowOf("Add likes")).id;
    await open(likes, "Add likes");
    const was = lastPanel()!.sections?.plan ?? "";
    api.tasksClick("editplan");
    await until("the plan in an editor tab", () => vscode.window.activeTextEditor?.document.uri.scheme === "vnoc-task", 30_000);
    const editor = vscode.window.activeTextEditor!;
    assert.strictEqual(editor.document.getText(), was, "the tab shows the plan as the core has it");
    assert.strictEqual(editor.document.languageId, "markdown");
    const added = "\nA like is kept once per user, and a post's author cannot unlike it for them.\n";
    await editor.edit((b) => b.insert(editor.document.positionAt(editor.document.getText().length), added));
    assert.ok(editor.document.isDirty);
    assert.ok(await editor.document.save(), "the save went through the core");
    await until("the plan in the panel", () => lastPanel()?.id === likes && (lastPanel()!.sections?.plan ?? "").includes("cannot unlike it for them"), 30_000);
    const entry = lastPanel()!.log.at(-1)!;
    assert.deepStrictEqual([entry.by, entry.kind, entry.text], ["you", "note", "edited the plan"]);
    assert.ok(!editor.document.isDirty);
    await vscode.commands.executeCommand("workbench.action.closeActiveEditor");
  });
});

suite("edit the rules of a task", () => {
  test("the rules of Add likes edited in their editor tab and saved: the panel of 1.1.2 shows the new line with Add likes as its source; emptied, they are gone", async function () {
    this.timeout(120_000);
    const likes = (await rowOf("Add likes")).id;
    await open(likes, "Add likes");
    assert.ok(lastPanel()!.controls.includes("rules"), "the core allows its rules to be edited");
    api.tasksClick("editrules");
    await until("the rules in an editor tab", () => vscode.window.activeTextEditor?.document.uri.scheme === "vnoc-task" && vscode.window.activeTextEditor.document.uri.path === `/${likes}/rules.md`, 30_000);
    let editor = vscode.window.activeTextEditor!;
    // the plan file of likes gave the unit a rule: the tab shows rules.md as the core has it
    const was = editor.document.getText();
    assert.strictEqual(was, "a like is never deleted by a post's author\n");
    assert.strictEqual(editor.document.languageId, "markdown");
    await editor.edit((b) => b.insert(editor.document.positionAt(was.length), "never delete a like by hand\n"));
    assert.ok(editor.document.isDirty);
    assert.ok(await editor.document.save(), "the save went through the core");
    // the task under it is told them, and says where they are from
    const save = (await tree()).rows.find((r) => r.number === "1.1.2")!;
    await open(save.id, save.line);
    const rule = () => lastPanel()!.sections?.rules.find((r) => r.lines[0] === "never delete a like by hand");
    await until("the new rule in the panel of 1.1.2", () => rule() !== undefined, 30_000);
    assert.strictEqual(rule()!.from, "Add likes", "its source is the task whose rules.md it is");
    await open(likes, "Add likes");
    const entry = lastPanel()!.log.at(-1)!;
    assert.deepStrictEqual([entry.by, entry.kind, entry.text], ["you", "note", "edited the rules"]);
    const file = path.join(workspace(), ".git", "vnoc", "tasks", "tasks", likes, "rules.md");
    assert.strictEqual(fs.readFileSync(file, "utf8"), `${was}never delete a like by hand\n`, "the file is rules.md, whole");
    await vscode.commands.executeCommand("workbench.action.closeActiveEditor");
    // emptied: the file is taken away and the line is gone from the panel of 1.1.2
    api.tasksClick("editrules");
    await until("the rules again", () => vscode.window.activeTextEditor?.document.uri.path === `/${likes}/rules.md` && vscode.window.activeTextEditor.document.getText() === `${was}never delete a like by hand\n`, 30_000);
    editor = vscode.window.activeTextEditor!;
    await editor.edit((b) => b.delete(new vscode.Range(new vscode.Position(0, 0), editor.document.positionAt(editor.document.getText().length))));
    assert.ok(await editor.document.save());
    assert.ok(!fs.existsSync(file), "an empty file takes rules.md away");
    await open(save.id, save.line);
    await until("the rule gone from the panel", () => rule() === undefined, 30_000);
    await vscode.commands.executeCommand("workbench.action.closeActiveEditor");
  });
});

suite("move a task", () => {
  test("1.1.3 dropped before 1.1.2: the numbers follow", async function () {
    this.timeout(60_000);
    const rows = (await tree()).rows;
    const two = rows.find((r) => r.number === "1.1.2")!;
    const three = rows.find((r) => r.number === "1.1.3")!;
    const before = said().length;
    api.tasksClick(`drop:${three.id}:before:${two.id}`);
    assert.strictEqual((await nextSaid(before, "the answer of move")).level, "info");
    await until("the numbers", () => last()!.rows.find((r) => r.id === three.id)?.number === "1.1.2" && last()!.rows.find((r) => r.id === two.id)?.number === "1.1.3", 30_000);
  });

  test("Move to… from the keyboard asks for the row, then the place, and does the same", async function () {
    this.timeout(60_000);
    const rows = (await tree()).rows;
    const second = rows.find((r) => r.number === "1.1.2")!;
    const third = rows.find((r) => r.number === "1.1.3")!;
    const before = said().length;
    // the second goes after the third: the order it had
    api.answerTaskChoices([third.id, "after"]);
    api.tasksClick(`moveto:${second.id}`);
    assert.strictEqual((await nextSaid(before, "the answer of move")).level, "info");
    await until("the numbers", () => last()!.rows.find((r) => r.id === second.id)?.number === "1.1.3", 30_000);
  });

  test("a move that would break an order is refused with the reason, and nothing changes", async function () {
    this.timeout(90_000);
    plan(RETIRE, top);
    // the page's drawing, not a look at the core: a plan from another process is told to the page by the core's poll, and a look at the core would be the page's news taken away
    await until("the unit retire drawn", () => last()!.rows.some((r) => r.line === "Retire rank_posts"), 30_000);
    const rows = (await tree()).rows.filter((r) => r.number?.startsWith("4."));
    const test = rows.find((r) => r.line === "test_rank_posts")!;
    const removal = rows.find((r) => r.line === "rank_posts")!;
    const rev = (await tree()).rev;
    const before = said().length;
    api.tasksClick(`drop:${removal.id}:before:${test.id}`);
    const refusal = await nextSaid(before, "the refusal");
    assert.strictEqual(refusal.level, "error");
    assert.ok(refusal.text.includes("removes before it") && refusal.text.includes("vnoc task move"), refusal.text);
    assert.strictEqual((await tree()).rev, rev, "nothing was written");
  });
});

suite("restore a deleted plan", () => {
  test("a deleted unit restored from the menu is back with its rows", async function () {
    this.timeout(90_000);
    const follows = (await rowOf("Follow users")).id;
    api.answerTaskMessages(["Delete"]);
    await api.taskDo(follows, { verb: "delete", label: "Delete", primary: false, ask: { kind: "confirm", text: "Delete Follow users?", yes: "Delete" } });
    await waitFor("the unit gone", async () => !(await tree()).rows.some((r) => r.id === follows), 30_000);
    const trash = await api.request<TasksTrash>("vnoc/tasksTrash");
    assert.deepStrictEqual(trash.rows.map((r) => [r.line, r.tasks]), [["Follow users", 4]]);
    const before = said().length;
    api.answerTaskChoices([trash.rows[0].entry]);
    api.tasksClick("restore");
    const answer = await nextSaid(before, "the answer of restore");
    assert.ok(answer.text.startsWith("restored: Follow users"), answer.text);
    await waitFor("the rows back", async () => {
      const rows = (await tree()).rows;
      return rows.some((r) => r.id === follows) && rows.some((r) => r.line === "Follow users");
    }, 30_000);
    assert.strictEqual((await api.request<TasksTrash>("vnoc/tasksTrash")).rows.length, 0);
  });
});

suite("what a task does not allow has no control", () => {
  test("a leaf has no +, a ripple has nothing, and a part has no why (it reads nothing): pressing the control that is not there writes nothing", async function () {
    this.timeout(90_000);
    const rows = (await tree()).rows;
    const router = rows.find((r) => r.number === "1.2.1")!;
    api.tasksClick(`open:${router.id}`);
    const ripple = rows.find((r) => r.kind === "ripple" && r.parent === router.id)!;
    await until("the ripple drawn", () => last()!.rows.some((r) => r.id === ripple.id), 30_000);
    const drawn = (id: string) => last()!.rows.find((r) => r.id === id)!;
    assert.deepStrictEqual(drawn(router.id).controls, ["move"], "a leaf is moved and nothing hangs on it");
    assert.deepStrictEqual(drawn(ripple.id).controls, [], "a ripple goes with its leaf");
    const unit = await rowOf("Add likes");
    assert.deepStrictEqual(drawn(unit.id).controls, ["add", "move"], "a unit takes a child, and the command moves it");
    await open((await rowOf("Show the counts")).id, "Show the counts");
    assert.ok(!lastPanel()!.controls.includes("why"), "a part writes nothing: no why");
    // the clicks of controls that are not there
    const rev = (await tree()).rev;
    const before = said().length;
    api.tasksClick(`add:${router.id}`);
    api.tasksClick(`moveto:${unit.id}`);
    api.tasksClick("why:0:a why no part has");
    await new Promise((resolve) => setTimeout(resolve, 1500));
    assert.strictEqual(said().length, before, "nothing was asked and nothing was said");
    assert.strictEqual((await tree()).rev, rev);
  });
});
