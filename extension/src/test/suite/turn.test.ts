import * as assert from "assert";
import { spawnSync } from "child_process";
import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";

import type { Notes } from "@vnoc/shared/messages";
import type { TaskButton, TasksTree, TasksTurn } from "@vnoc/shared/tasks.ts";
import { canvasTabs, guarded, soft, until } from "./util";

// Your turn and your verbs, in a real window, on Miniblog (docs/29-tasks/build/05 TK24; `runTest.ts` gives this suite a window of its own, a copy of `crates/vnoc/tests/fixtures/miniblog` made a git repository).
// The three plans are made by the built `vnoc task plan` as an agent's session, in another process, as a terminal would: three plans nobody approved. The suite cannot see the pages, so it reads what
// the section and the panel post (`tasksDrawn`, `taskDrawn`), presses through the host (`tasksClick`), and answers what a button asks (the input box, the pick, the yes) through the queues of the api.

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
  tasksStatus(): string | null;
  tasksStatusClick(): void;
  taskMessages(): Said[];
  answerTaskMessages(answers: (string | undefined)[] | null): void;
  answerTaskInputs(answers: (string | undefined)[] | null): void;
  answerTaskPicks(answers: (string[] | undefined)[] | null): void;
  taskDo(id: string, button: TaskButton): Promise<void>;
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
const planFile = (name: string) => fs.readFileSync(path.join(vscode.extensions.getExtension("vnoc.vnoc")!.extensionPath, "..", "crates/vnoc/tests/fixtures/miniblog-plan", name), "utf8");

/** `vnoc task <args>` in the workspace, as a terminal runs it: the built binary and the Python driver the window's core reads the code with. `agent`: the command is an agent's, not yours. */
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

/** Plans one file of the fixture under the project's top task. Gives the id of the first task it made. */
function plan(file: string, top?: string, agent = false): string {
  const body = planFile(`${file}.toml`).replaceAll('"TOP"', `"${top ?? ""}"`);
  return JSON.parse(vnoc(["plan", "--file", "-", "--json"], body, agent)).answer.tasks[0].id;
}

const last = (): Drawn | undefined => api.tasksDrawn().at(-1);
const lastPanel = (): PanelDrawn | undefined => api.taskDrawn().at(-1);
/** The line a panel was sent back with, as its SENT BACK section drew it: none when it was not. */
const sentBack = () => lastPanel()?.sections?.sentBack ?? undefined;
const turn = () => api.request<TasksTurn>("vnoc/tasksTurn");
const tree = () => api.request<TasksTree>("vnoc/tasks");
const idOf = async (line: string): Promise<string> => {
  const row = (await tree()).rows.find((r) => r.line === line);
  assert.ok(row, `the core has no row ${line}`);
  return row.id;
};
const said = (): Said[] => api.taskMessages();
/** Selects a task as a click on its row does, and waits for its panel to be drawn. */
async function open(id: string, line: string): Promise<void> {
  api.tasksClick(`row:${id}`);
  await until(`the panel of ${line}`, () => lastPanel()?.id === id && lastPanel()!.head?.line === line, 30_000);
}
const verbs = () => lastPanel()?.buttons.map((b) => b.verb);

suiteSetup(async function () {
  this.timeout(120_000);
  api = guarded(await vscode.extensions.getExtension("vnoc.vnoc")!.activate());
  await vscode.commands.executeCommand("vnoc.structure.focus");
  await until("the STRUCTURE page to exist", () => api.sidebarOpen(), 30_000);
  await until("the TASKS section to draw", () => api.tasksDrawn().length > 0, 30_000);
  // nothing is asked of the user: what a button asks is answered by the suite, and what it says is read
  api.answerTaskMessages([]);
});

suite("Your turn", () => {
  let top = "";

  test("with no plan nothing waits, the status bar has no item, and no folder was made", async () => {
    assert.strictEqual(api.tasksStatus(), null);
    assert.strictEqual(last()!.yourTurn, null);
    assert.strictEqual(fs.existsSync(path.join(workspace(), ".git", "vnoc")), false, "asking what waits for you makes nothing");
  });

  test("a plan written in a terminal appears in Your turn, and the count is on the title and in the status bar", async function () {
    this.timeout(120_000);
    top = plan("miniblog");
    plan("likes", top, true);
    await until("the first plan on the title", () => last()?.yourTurn === 1, 30_000);
    plan("follows", top, true);
    plan("rename", top, true);
    await until("the three plans on the title", () => last()?.yourTurn === 3, 30_000);
    await until("the three in the status bar", () => api.tasksStatus() === "$(checklist) 3", 30_000);
    assert.strictEqual((await turn()).count, 3);
  });

  test("the filter Your turn lists the three, longest waiting first, each with its mark, its line and how long it has waited", async () => {
    api.tasksClick("filter:turn");
    await until("the list", () => last()?.filter === "turn" && last()!.turn.length === 3);
    const rows = last()!.turn;
    assert.deepStrictEqual(rows.map((r) => [r.mark, r.number, r.line, r.button]), [["◇", "1", "Add likes", "Look"], ["◇", "2", "Follow users", "Look"], ["◇", "3", "Rename Post.body to text", "Look"]]);
    assert.ok(rows.every((r) => r.about.startsWith("a plan · ") && r.waited !== null), "each says what it is and how long it has waited");
    assert.ok(rows[0].about.includes("leaves"), `likes says its leaves: ${rows[0].about}`);
  });

  test("a click on the status bar item shows the section on Your turn", async () => {
    api.tasksClick("filter:all");
    await until("the whole tree", () => last()?.filter === "all");
    api.tasksStatusClick();
    await until("Your turn", () => last()?.filter === "turn" && last()!.folded === false);
  });

  test("a click on a row of Your turn selects its task, and the panel has its summary, its widest ripples and its verbs", async function () {
    this.timeout(60_000);
    const rename = await idOf("Rename Post.body to text");
    api.tasksClick(`turnrow:${rename}`);
    await until("the panel of the rename", () => lastPanel()?.id === rename && lastPanel()!.head?.state === "proposed", 30_000);
    assert.deepStrictEqual(verbs(), ["approve", "send-back", "delete", "drop"], "one part, so nothing to leave out of several");
    assert.strictEqual(lastPanel()!.plan, "1 leaf · changes 1 node");
    assert.strictEqual(lastPanel()!.widest.length, 1);
    assert.strictEqual(lastPanel()!.widest[0].nodes, 4);
    assert.ok(lastPanel()!.widest[0].said?.startsWith("a renamed field breaks every user"), `the line it gave: ${lastPanel()!.widest[0].said}`);
    assert.ok(canvasTabs().length > 0, "the panel is in the canvas");
  });
});

suite("your verbs", () => {
  test("Approve without 1.1 Store likes is refused with the need that names it, and nothing changes", async function () {
    this.timeout(60_000);
    const likes = await idOf("Add likes");
    const store = await idOf("Store likes");
    await open(likes, "Add likes");
    assert.deepStrictEqual(verbs(), ["approve", "approve-without", "send-back", "delete", "drop"]);
    const before = said().length;
    api.answerTaskPicks([[store]]);
    api.tasksClick("verb:approve-without");
    await until("the refusal", () => said().length > before, 30_000);
    const refusal = said().at(-1)!;
    assert.strictEqual(refusal.level, "error");
    assert.ok(refusal.text.includes("save_like"), `the need names it: ${refusal.text}`);
    assert.strictEqual((await turn()).count, 3, "nothing was written");
    assert.strictEqual(lastPanel()!.head?.state, "proposed");
  });

  test("Approve without 1.2 Show them approves the rest: its leaves are todo, 1.2 is dropped, likes leaves Your turn, the count is 2", async function () {
    this.timeout(60_000);
    const likes = await idOf("Add likes");
    const show = await idOf("Show them");
    const before = said().length;
    api.answerTaskPicks([[show]]);
    api.tasksClick("verb:approve-without");
    await until("the answer", () => said().length > before, 30_000);
    assert.strictEqual(said().at(-1)!.level, "info");
    assert.ok(said().at(-1)!.text.startsWith("approved: Add likes"), said().at(-1)!.text);
    await until("the count to be 2", () => last()?.yourTurn === 2 && api.tasksStatus() === "$(checklist) 2", 30_000);
    const rows = (await tree()).rows;
    const unit = rows.find((r) => r.id === likes)!;
    assert.notStrictEqual(unit.state, "proposed", "the unit is approved");
    assert.strictEqual(rows.find((r) => r.id === show), undefined, "1.2 is dropped: no row");
    assert.ok(rows.filter((r) => r.number?.startsWith("1.1.")).every((r) => r.state !== "proposed"), "its leaves are todo, not proposed");
    assert.deepStrictEqual(last()!.turn.map((r) => r.line), ["Follow users", "Rename Post.body to text"]);
    await until("the panel to follow", () => lastPanel()?.id === likes && lastPanel()!.head?.state !== "proposed" && verbs()!.join() === "drop", 30_000);
  });

  test("Approve on the rename: the count is 1", async function () {
    this.timeout(60_000);
    const rename = await idOf("Rename Post.body to text");
    await open(rename, "Rename Post.body to text");
    const before = said().length;
    api.tasksClick("verb:approve");
    await until("the answer", () => said().length > before, 30_000);
    assert.ok(said().at(-1)!.text.startsWith("approved: Rename Post.body to text"), said().at(-1)!.text);
    await until("the count to be 1", () => last()?.yourTurn === 1 && api.tasksStatus() === "$(checklist) 1", 30_000);
  });

  test("Send back on follows with a line: the panel shows SENT BACK with the line, and it stays proposed", async function () {
    this.timeout(60_000);
    const follows = await idOf("Follow users");
    await open(follows, "Follow users");
    assert.strictEqual(sentBack(), undefined);
    api.answerTaskInputs(["only the posts of users one follows"]);
    api.tasksClick("verb:send-back");
    await until("the SENT BACK line", () => sentBack()?.text === "only the posts of users one follows", 30_000);
    assert.strictEqual(sentBack()!.by, "you", "by you, by a click");
    assert.strictEqual(lastPanel()!.head?.state, "proposed");
    assert.strictEqual((await turn()).count, 1, "still waiting for you");
  });

  test("Escape in the input box sends nothing", async function () {
    this.timeout(30_000);
    const follows = await idOf("Follow users");
    const before = said().length;
    api.answerTaskInputs([undefined]);
    await api.taskDo(follows, { verb: "send-back", label: "Send back", primary: false, ask: { kind: "line", title: "Send back 2 Follow users", prompt: "What should change?" } });
    assert.strictEqual(said().length, before, "nothing was said");
    assert.strictEqual(sentBack()?.text, "only the posts of users one follows", "no second line was sent: it is still the one line");
  });

  test("Drop on a todo leaf with a why: its row goes, and its parent counts it", async function () {
    this.timeout(60_000);
    const count = (await tree()).rows.find((r) => r.line === "count_likes")!;
    // the whole tree, with 1.1 unfolded: the leaf is a row, and its parent will count it
    api.tasksClick("filter:all");
    api.tasksClick(`open:${await idOf("Add likes")}`);
    api.tasksClick(`open:${await idOf("Store likes")}`);
    await until("the leaf's row", () => last()?.rows.some((r) => r.line === "count_likes") === true);
    await open(count.id, "count_likes");
    assert.deepStrictEqual(verbs(), ["drop"]);
    api.answerTaskInputs(["not needed in the first version"]);
    api.tasksClick("verb:drop");
    await until("the row to go", () => !last()!.rows.some((r) => r.line === "count_likes"), 30_000);
    const store = last()!.rows.find((r) => r.line === "Store likes");
    assert.strictEqual(store?.dropped, "1 dropped");
    assert.ok(said().at(-1)!.text.startsWith("dropped: "), said().at(-1)!.text);
    await until("the panel to say it is gone", () => lastPanel()?.id === count.id && lastPanel()!.head?.state === "dropped", 30_000);
    assert.deepStrictEqual(verbs(), [], "a dropped task has no verb");
  });

  test("a refusal (approve a task in the middle of a proposed unit) is shown with its reason and changes nothing", async function () {
    this.timeout(60_000);
    const feed = (await tree()).rows.find((r) => r.line === "build_feed")!;
    await open(feed.id, "build_feed");
    assert.ok(!verbs()!.includes("approve"), "the core gave no Approve to a task in the middle");
    const before = said().length;
    await api.taskDo(feed.id, { verb: "approve", label: "Approve", primary: true, ask: null });
    assert.strictEqual(said().length, before + 1);
    const refusal = said().at(-1)!;
    assert.strictEqual(refusal.level, "error");
    assert.ok(refusal.text.includes("in the middle of a proposed plan") && refusal.text.includes("approve Follow users"), refusal.text);
    assert.strictEqual((await turn()).count, 1);
  });

  test("Delete on a proposed unit asks once: it is gone, and `vnoc task restore` in a terminal brings it back", async function () {
    this.timeout(60_000);
    const follows = await idOf("Follow users");
    await open(follows, "Follow users");
    // dismissed: nothing is deleted
    const before = said().length;
    api.answerTaskMessages([undefined]);
    api.tasksClick("verb:delete");
    await until("the question", () => said().length > before, 30_000);
    assert.strictEqual(said().at(-1)!.level, "warn");
    assert.ok(said().at(-1)!.text.startsWith("Delete Follow users and its "), said().at(-1)!.text);
    assert.deepStrictEqual(said().at(-1)!.buttons, ["Delete"]);
    assert.ok((await tree()).rows.some((r) => r.id === follows), "dismissed: still there");
    // yes
    api.answerTaskMessages(["Delete", undefined]);
    api.tasksClick("verb:delete");
    await until("the unit to go", () => !last()!.rows.some((r) => r.line === "Follow users") && last()!.yourTurn === null, 30_000);
    await until("the status bar to go", () => api.tasksStatus() === null, 30_000);
    const answer = said().at(-1)!.text;
    assert.ok(answer.startsWith("deleted: Follow users"), answer);
    // the restore is the command's own, in a terminal
    vnoc(["restore", trashEntry()]);
    await until("the unit back", () => last()!.rows.some((r) => r.line === "Follow users") && last()!.yourTurn === 1, 30_000);
    await until("the status bar back", () => api.tasksStatus() === "$(checklist) 1", 30_000);
  });

  test("an act by a click is yours, and the page showed no error", async () => {
    const follows = await idOf("Follow users");
    const log = fs.readFileSync(path.join(workspace(), ".git", "vnoc", "tasks", "tasks", follows, "log.jsonl"), "utf8");
    assert.ok(log.includes('"type":"sent-back"') && log.includes('"by":"you"'), log);
    assert.deepStrictEqual(api.webviewErrors(), []);
  });
});

/** The entry the store's trash has for what was deleted: the folder the command names in `vnoc task restore <entry>`. */
function trashEntry(): string {
  const dir = path.join(workspace(), ".git", "vnoc", "tasks", "trash");
  const entries = fs.existsSync(dir) ? fs.readdirSync(dir).sort() : [];
  assert.ok(entries.length > 0, "the trash has an entry");
  return entries[entries.length - 1];
}
