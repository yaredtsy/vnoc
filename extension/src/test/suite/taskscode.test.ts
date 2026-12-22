import * as assert from "assert";
import { spawnSync } from "child_process";
import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";

import type { Intent } from "@vnoc/shared/session.ts";
import type { Notes, StructureResult } from "@vnoc/shared/messages";
import type { TasksOnCode, TasksTree } from "@vnoc/shared/tasks.ts";
import { approveTop, guarded, soft, until } from "./util";

// The plan on the code, in a real window, on Miniblog (docs/29-tasks/build/05 TK25; `runTest.ts` gives this suite a window of its own, a copy of `crates/vnoc/tests/fixtures/miniblog` made a git repository).
// The plans are made by the built `vnoc task plan`, in another process, as a terminal would. The suite cannot see the pages, so it reads what they post (`onCodeDrawn`: the ghost rows and the marks of the
// STRUCTURE view, the ghost cards, the marks and the lens of the canvas) and presses through the host (`dispatch`, `taskSelect`, `openMarks`).

type Drawn = Extract<Notes, { type: "onCodeDrawn" }>;
interface Api {
  structure(): Promise<StructureResult>;
  dispatch(intent: Intent, context?: string): void;
  onCodeDrawn(surface: "sidebar" | "canvas"): Drawn | null;
  structureShown(): Extract<Notes, { type: "structureShown" }> | null;
  plannedShown(): boolean;
  plannedSwitch(): Extract<Notes, { type: "plannedSwitch" }> | null;
  plannedClick(): void;
  clickCard(key: string): void;
  taskDrawn(): Extract<Notes, { type: "taskDrawn" }>[];
  taskSelect(id: string | null): void;
  taskSelected(): string | null;
  openMarks(key: string): void;
  sidebarOpen(): boolean;
  sidebarPosts(): { context: string; rows: number; selected: string | null }[];
  session(): unknown;
  webviewErrors(): string[];
  cli: { binaryPath(): string | undefined; driverPaths(): string[] };
  request<T>(method: string, params?: object): Promise<T>;
  showTasks(key: string, context: string): Promise<void>;
  newTaskHere(key: string): Promise<void>;
  answerTaskChoices(answers: (string | undefined)[] | null): void;
  answerTaskInputs(answers: (string | undefined)[] | null): void;
  answerTaskMessages(answers: (string | undefined)[] | null): void;
  tasksDrawn(): Extract<Notes, { type: "tasksDrawn" }>[];
  tasksClick(what: string): void;
  tasksPageDrawn(): Extract<Notes, { type: "tasksPageDrawn" }>[];
  tasksPageClick(what: string): void;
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

const sidebar = (): Drawn | null => api.onCodeDrawn("sidebar");
const canvas = (): Drawn | null => api.onCodeDrawn("canvas");
const ghostIds = (d: Drawn | null): string[] => (d?.ghosts ?? []).map((g) => g.id);
const marksOf = (d: Drawn | null, id: string) => d?.marks.find((m) => m.id === id);
const tree = () => api.request<TasksTree>("vnoc/tasks");
const idOf = async (line: string): Promise<string> => {
  const row = (await tree()).rows.find((r) => r.line === line);
  assert.ok(row, `the core has no row ${line}`);
  return row.id;
};

/** `until`, and when it times out, what the page last said: a failure that names its cause is worth more than a timeout. */
async function seen(label: string, cond: () => boolean, ms = 30_000): Promise<void> {
  try {
    await until(label, cond, ms);
  } catch (e) {
    throw new Error(`${(e as Error).message}: the sidebar's note ${JSON.stringify(sidebar())}; its last drawing ${JSON.stringify(api.sidebarPosts().at(-1))}; the session ${JSON.stringify(api.session()).slice(0, 600)}`);
  }
}

const SAVE = "blog/store/likes.py::save_like";
const COUNT = "blog/store/likes.py::count_likes";
const LIKE = "blog/models/like.py::Like";
const RANK = "blog/feed.py::rank_posts";

suiteSetup(async function () {
  this.timeout(180_000);
  api = guarded(await vscode.extensions.getExtension("vnoc.vnoc")!.activate());
  await vscode.commands.executeCommand("vnoc.structure.focus");
  await until("the STRUCTURE page to exist", () => api.sidebarOpen(), 30_000);
  // Miniblog's plans: likes by you (so it is approved), follows and rename by an agent (proposed)
  const top = plan("miniblog");
  plan("likes", top);
  approveTop(workspace(), top);
  plan("follows", top, true);
  plan("rename", top, true);
  // the session can only open what the host's tree has, and the host reads the tree when the page asks: wait for the page's rows, then open the code the rows are made of
  await until("the structure's rows", () => (api.sidebarPosts().at(-1)?.rows ?? 0) > 0, 60_000);
  api.dispatch({ type: "expand", ids: ["blog", "blog/store", "blog/feed.py"] });
});

suite("the plan on the structure", () => {
  test("a new workspace shows no ghost and no +N planned; a task's touch on a ghost says *not shown*, and its code is still lit; the canvas's button turns them on and says so", async function () {
    this.timeout(150_000);
    assert.strictEqual(api.plannedShown(), false, "off until it is switched on");
    // there is something to hide: the core puts ghosts on the code, and the host passes none on
    assert.ok((await api.request<TasksOnCode>("vnoc/tasksOnCode", {})).ghosts.length > 0);
    assert.ok(!JSON.stringify((await api.structure()).root).includes('"planned":true'), "the structure is the code's");
    // the panel of 1.1.2 save_like, which creates a ghost and reads another: both rows say so, and the canvas is up with its button not pressed
    const save = (await tree()).rows.find((r) => r.number === "1.1.2")!.id;
    api.taskSelect(save);
    const panel = () => api.taskDrawn().at(-1);
    await seen("both rows not shown", () => panel()?.id === save && panel()!.notShown.length === 2, 60_000);
    assert.deepStrictEqual(panel()!.notShown, [SAVE, LIKE]);
    await until("the button of the canvas", () => api.plannedSwitch() !== null);
    assert.deepStrictEqual([api.plannedSwitch()!.pressed, api.plannedSwitch()!.label], [false, "Planned nodes: hidden"]);
    assert.deepStrictEqual([ghostIds(sidebar()), sidebar()?.marks ?? [], ghostIds(canvas()), canvas()?.marks ?? []], [[], [], [], []], "no ghost, no ▣, no +N planned");
    // selecting a task still lights the code it touches: 1.2.2 changes rank_posts, which is there
    api.taskSelect((await tree()).rows.find((r) => r.number === "1.2.2")!.id);
    await seen("rank_posts lit with the planned nodes off", () => canvas()?.lens?.lit.includes(RANK) === true, 60_000);
    api.taskSelect(save);
    await until("the panel of save_like again", () => panel()?.id === save && panel()!.notShown.length === 2);
    api.plannedClick();
    await seen("the ghosts", () => api.plannedShown() && api.plannedSwitch()?.pressed === true && ghostIds(sidebar()).includes("blog/store/likes.py") && panel()?.notShown.length === 0, 60_000);
    assert.strictEqual(api.plannedSwitch()!.label, "Planned nodes: shown");
  });

  test("blog/store/likes.py is a ghost row with two ghost rows under it, in the plan's order, and `blog/store` says +1 planned", async function () {
    this.timeout(90_000);
    // the ghost file stands in `blog/store` once the host has laid the plan into its tree; then it can be opened, as a folder is
    await seen("the ghost file in the list", () => ghostIds(sidebar()).includes("blog/store/likes.py"), 30_000);
    api.dispatch({ type: "expand", ids: ["blog/store/likes.py"] });
    await until("the ghost rows of likes", () => ghostIds(sidebar()).includes(COUNT), 60_000);
    const rows = sidebar()!.ghosts;
    const at = rows.findIndex((g) => g.id === "blog/store/likes.py");
    assert.ok(at >= 0, JSON.stringify(rows));
    assert.deepStrictEqual(rows.slice(at, at + 3).map((g) => [g.id, g.depth, g.words]), [
      ["blog/store/likes.py", rows[at].depth, "created by the first of 1.1.2, 1.1.3"],
      [SAVE, rows[at].depth + 1, "planned · 1.1.2"],
      [COUNT, rows[at].depth + 1, "planned · 1.1.3"],
    ]);
    assert.strictEqual(marksOf(sidebar(), "blog/store")?.planned, "+1 planned");
    // a ghost is no file of the code: the structure's own count is the code's
    const raw = await api.request<StructureResult>("vnoc/structure");
    const now = await api.structure();
    assert.deepStrictEqual(now.stats, raw.stats, "no ghost is counted in the structure's numbers");
  });

  test("rank_posts's row has ▣ 2: likes 1.2.2 changes it, and so does the rename's 3.2.4", async () => {
    await until("the mark of rank_posts", () => marksOf(sidebar(), RANK)?.count === 2, 30_000);
    const mark = marksOf(sidebar(), RANK)!;
    assert.deepStrictEqual(mark.changes, ["✎ 1.2.2", "✎ 3.2.4"], "what changes it, with each leaf's number");
    assert.strictEqual(mark.removed, false);
  });

  test("a hovered row's buttons keep their room: at 460 px the words of a ghost and the `▣ 2` of rank_posts stay where they stand and the buttons meet neither; at 210 px the buttons float and a name keeps its 12 characters", async function () {
    this.timeout(120_000);
    const meets = (a: [number, number], b: [number, number]) => a[0] < b[1] - 0.5 && b[0] < a[1] - 0.5;
    const rowOf = (id: string) => api.structureShown()?.rows.find((r) => r.id === id);
    const held = async (width: number) => {
      api.tasksClick(`structure:width:${width}`);
      await until(`the list drawn ${width} px wide`, () => Math.abs((api.structureShown()?.width ?? 0) - width) <= 2 && (api.structureShown()?.rows.length ?? 0) > 0, 30_000);
    };
    try {
      api.dispatch({ type: "expand", ids: ["blog/store/likes.py"] });
      await seen("the ghost rows of likes", () => ghostIds(sidebar()).includes(COUNT), 30_000);
      await held(460);
      await until("the rows of the ghost and of rank_posts", () => rowOf(COUNT) !== undefined && rowOf(RANK) !== undefined, 30_000);
      const before = { ghost: rowOf(COUNT)!, rank: rowOf(RANK)! };
      // the ghost has its words and no button: nothing of it can be covered (TK25: a ghost row has no buttons, no menu)
      assert.ok(before.ghost.boxes.state !== null, `the ghost's words are drawn: ${JSON.stringify(before.ghost)}`);
      assert.strictEqual(before.ghost.boxes.actions, null, "a ghost row keeps no column: it has no button");
      // rank_posts: `▣ 2` and the column kept for its three buttons (↗ · ⌖ · +), empty until hover
      assert.ok(before.rank.boxes.marks !== null, `rank_posts's mark is drawn: ${JSON.stringify(before.rank)}`);
      assert.ok(before.rank.boxes.actions !== null && !before.rank.boxes.actions.shown, "the column is kept, and empty until hover");
      assert.strictEqual(before.rank.boxes.actions.at[1] - before.rank.boxes.actions.at[0], 66, "a function keeps three buttons' room, 22 px each");
      assert.ok(!meets(before.rank.boxes.marks, before.rank.boxes.actions.at), "the mark and the column do not meet");
      // hovered: the buttons show in their column; every part of the right side is where it was
      for (const id of [COUNT, RANK]) {
        api.tasksClick(`structure:hover:${id}`);
        await until(`${id} held as hovered`, () => id === COUNT || rowOf(id)?.boxes.actions?.shown === true);
        await new Promise((r) => setTimeout(r, 300));
        const now = rowOf(id)!;
        const was = id === COUNT ? before.ghost : before.rank;
        assert.strictEqual(now.name, was.name, `${id}: the name did not change on hover`);
        for (const part of ["description", "marks", "state", "tours", "cursor"] as const) assert.deepStrictEqual(now.boxes[part], was.boxes[part], `${id}: the ${part} did not move on hover`);
        if (id === RANK) {
          assert.deepStrictEqual(now.boxes.actions!.at, was.boxes.actions!.at, "the column did not move");
          assert.ok(now.boxes.actions!.shown, "the buttons show");
          assert.ok(!meets(now.boxes.marks!, now.boxes.actions!.at), `the buttons do not meet the mark: ${JSON.stringify(now.boxes)}`);
        } else assert.strictEqual(now.boxes.actions, null, "a hovered ghost still has no button");
      }
      // at 210 px the column is not kept: the buttons float over the row's end, and a name that has nothing after it keeps its first 12 characters
      api.tasksClick(`structure:hover:${RANK}`);
      await held(210);
      await until("rank_posts's buttons floating", () => rowOf(RANK)?.boxes.actions?.shown === true && (rowOf(RANK)?.boxes.actions?.at[1] ?? 0) >= 205);
      const floating = rowOf(RANK)!.boxes.actions!;
      assert.ok(floating.at[1] - floating.at[0] <= 66 + 8, `floating, they are as wide as they are: ${JSON.stringify(floating)}`);
      api.tasksClick("structure:hover:");
      // a row with nothing after its name keeps its first 12 characters, or all of it when it has fewer (the fixture has no name of more): the buttons take none of its room
      const plain = api.structureShown()!.rows.filter((r) => r.boxes.marks === null && r.boxes.description === null && r.boxes.state === null && r.boxes.tours === null && r.boxes.cursor === null);
      assert.ok(plain.length >= 5, `rows with nothing after the name: ${JSON.stringify(api.structureShown()!.rows.map((r) => [r.id, r.name]))}`);
      const full = (id: string) => id.split("::").at(-1)!.split("/").at(-1)!;
      for (const r of plain) {
        api.tasksClick(`structure:hover:${r.id}`);
        await until(`${r.id}'s buttons floating`, () => rowOf(r.id)?.boxes.actions?.shown === true);
        const name = rowOf(r.id)!.name;
        assert.ok(name.length >= Math.min(12, full(r.id).length) && full(r.id).startsWith(name), `${r.id} keeps its first 12 characters at 210 px, hovered: ${JSON.stringify(name)}`);
      }
    } finally {
      api.tasksClick("structure:hover:");
      api.tasksClick("structure:width:");
    }
    assert.deepStrictEqual(api.webviewErrors(), [], "no page showed an error");
  });

  test("Show Planned Nodes off: no ghost row and no mark; on again, they are back, and a reload keeps what was chosen", async function () {
    this.timeout(150_000);
    assert.strictEqual(api.plannedShown(), true, "switched on by the first test");
    // the item of the ⋯ menu while they are shown (`✓ Show Planned Nodes`)
    await vscode.commands.executeCommand("vnoc.togglePlannedOn");
    await until("no ghost row and no mark", () => sidebar()!.ghosts.length === 0 && sidebar()!.marks.length === 0, 30_000);
    assert.strictEqual(api.plannedShown(), false);
    assert.ok(!(await api.structure()).root.children.some((c) => c.planned), "the structure is the code's");
    // the button of the view's title while they are hidden
    await vscode.commands.executeCommand("vnoc.plannedHiddenButton");
    // (what was open in a ghost is forgotten when the ghost went: the session closes what the tree no longer has)
    await until("the ghosts again", () => ghostIds(sidebar()).includes("blog/store/likes.py") && marksOf(sidebar(), RANK)?.count === 2, 60_000);
    assert.strictEqual(api.plannedShown(), true);
    const before = api.sidebarPosts().length;
    await vscode.commands.executeCommand("workbench.action.webview.reloadWebviewAction");
    await until("the pages again, with the ghosts", () => api.sidebarPosts().length > before && ghostIds(sidebar()).includes("blog/store/likes.py") && api.plannedSwitch()?.pressed === true, 60_000);
    assert.strictEqual(api.plannedShown(), true);
  });
});

suite("the plan on the canvas", () => {
  test("selecting 1.1.2 save_like rings its ghost card on the canvas and dims the rest", async function () {
    this.timeout(120_000);
    const save = (await tree()).rows.find((r) => r.number === "1.1.2")!.id;
    api.taskSelect(save);
    await until("the ghost card ringed", () => canvas()?.lens?.task === save && canvas()!.lens!.ringed === SAVE, 60_000);
    const lens = canvas()!.lens!;
    assert.strictEqual(lens.mode, "ring");
    assert.deepStrictEqual(lens.lit, [SAVE], "the card it lights");
    assert.ok(lens.dimmed.length > 0 && !lens.dimmed.includes(SAVE), `the rest is dim: ${JSON.stringify(lens.dimmed)}`);
    const card = canvas()!.ghosts.find((g) => g.id === SAVE);
    assert.strictEqual(card?.words, "planned · 1.1.2", "its second line: state, number");
  });

  test("selecting 1.1 Store likes fits its three nodes", async function () {
    this.timeout(120_000);
    const store = await idOf("Store likes");
    api.taskSelect(store);
    await until("the three nodes lit", () => canvas()?.lens?.task === store && canvas()!.lens!.lit.length === 3, 60_000);
    const lens = canvas()!.lens!;
    assert.strictEqual(lens.mode, "fit");
    assert.strictEqual(lens.ringed, null);
    assert.deepStrictEqual([...lens.lit].sort(), [COUNT, LIKE, SAVE].sort());
  });

  test("clicking ▣ 2 on rank_posts opens its two lines, the task that writes it first", async function () {
    this.timeout(120_000);
    api.taskSelect(null);
    await until("the lens off", () => canvas()?.lens === null, 30_000);
    api.dispatch({ type: "reveal", id: RANK, canvas: true });
    await until("the mark on the card", () => marksOf(canvas(), RANK)?.count === 2, 60_000);
    assert.deepStrictEqual(marksOf(canvas(), RANK)!.lines, [], "closed");
    api.openMarks(RANK);
    await until("its lines", () => (marksOf(canvas(), RANK)?.lines.length ?? 0) === 2, 30_000);
    const lines = marksOf(canvas(), RANK)!.lines;
    assert.ok(lines[0].startsWith("✎ 1.2.2 · "), lines[0]);
    assert.ok(lines[1].startsWith("✎ 3.2.4 · "), `the rename's leaf: ${lines[1]}`);
    api.openMarks(RANK);
    await until("closed again", () => marksOf(canvas(), RANK)?.lines.length === 0, 30_000);
    assert.deepStrictEqual(api.webviewErrors(), [], "no page showed an error");
  });

  test("a ghost's card is dashed and has no calls to read: nothing was asked of the core for it", async () => {
    // the cards the host probes are the code's: a ghost's key is not one of them
    const raw = await api.request<StructureResult>("vnoc/structure");
    const names = new Set<string>();
    const walk = (n: { id: string; children: any[] }) => (names.add(n.id), n.children.forEach(walk));
    walk(raw.root);
    assert.ok(!names.has(SAVE), "the code has no such node");
    assert.ok(canvas()!.ghosts.length > 0, "and the canvas draws its ghost cards");
  });
});

// ── from a node to its tasks (docs/29-tasks/build/05 TK25b) ─────────────────────────────────────────────────────────────

const TASKS = () => api.tasksDrawn().at(-1);
const touches = () => (TASKS()?.rows ?? []).filter((r) => r.touch !== null).map((r) => `${r.number ?? ""} ${r.touch}`.trim());
const FEED = "blog/feed.py::build_feed";

suite("from a node to its tasks", () => {
  test("`▣ 2` on rank_posts sets the filter: its two tasks, in the plan's order; ✕ clears it", async function () {
    this.timeout(120_000);
    api.taskSelect(null);
    await api.showTasks(RANK, "main");
    await seen("the filter on rank_posts", () => TASKS()?.filter === "node" && TASKS()?.on === "On blog/feed.py::rank_posts" && touches().length === 2);
    assert.deepStrictEqual(touches(), ["1.2.2 ✎ 1.2.2", "3.2.4 ✎ 3.2.4"]);
    api.tasksClick("clearfilter");
    await seen("the filter off", () => TASKS()?.filter === "all" && TASKS()?.on === null);
  });

  test("on blog/store: what writes it (1.1.2, 1.1.3), then what reads it (1.2.1 reads save_like), and the rename's 3.2.3; each with its parents", async function () {
    this.timeout(120_000);
    await api.showTasks("blog/store", "main");
    await seen("the filter on blog/store", () => TASKS()?.on === "On blog/store" && touches().length === 5);
    assert.deepStrictEqual(touches(), ["1.1.2 + 1.1.2", "1.1.3 + 1.1.3", "1.2.1 · reads 1.2.1", "1.2.2 · reads 1.2.2", "3.2.3 ✎ 3.2.3"]);
    const rows = TASKS()!.rows;
    assert.ok(rows.some((r) => r.touch === null && r.depth === 0), "a unit above them, with no touch of its own");
    api.tasksClick("filter:all");
  });

  test("a node with nothing planned says so, and New Task Here… is there; the filter follows the selection while it is on", async function () {
    this.timeout(120_000);
    await api.showTasks("blog/api/comments.py", "main");
    await seen("nothing planned here", () => TASKS()?.on === "On blog/api/comments.py" && TASKS()?.empty === "nothing planned here");
    assert.deepStrictEqual(TASKS()!.rows, []);
    api.dispatch({ type: "select", id: RANK }, "main");
    await seen("the filter followed the selection", () => TASKS()?.on === "On blog/feed.py::rank_posts" && touches().length === 2);
    api.tasksClick("filter:all");
  });

  test("New Task Here…: an idea is a draft about the node, in its `▣`; a leaf asks the part and is a leaf on it", async function () {
    this.timeout(180_000);
    api.answerTaskMessages([]); // what the host says of an add is not waited for: a message is shown until it is dismissed
    const before = marksOf(sidebar(), FEED)?.count ?? 0;
    api.answerTaskChoices(["idea"]);
    api.answerTaskInputs(["Cache the feed"]);
    await api.newTaskHere(FEED);
    await until("the idea in build_feed's mark", () => marksOf(sidebar(), FEED)?.count === before + 1, 60_000);
    await api.showTasks(FEED, "main");
    await seen("the idea in the filter", () => touches().some((t) => t.includes("· about")));
    assert.ok((TASKS()?.rows ?? []).some((r) => r.line === "Cache the feed" && r.mark === "◌"), "a draft row");
    api.tasksClick("filter:all");
    // a leaf: the part is asked, then what it does to the node, then its description
    const follows = await idOf("Follow users");
    api.answerTaskChoices(["leaf", follows, "adds"]);
    api.answerTaskInputs(["a cache beside the feed"]);
    await api.newTaskHere(FEED);
    await until("the leaf in build_feed's mark", () => marksOf(sidebar(), FEED)?.count === before + 2, 60_000);
    api.answerTaskChoices(null);
    api.answerTaskInputs(null);
    api.answerTaskMessages(null);
    assert.deepStrictEqual(api.webviewErrors(), []);
  });

  test("the Tasks page's `code ▾`: On the selected node filters the List, the words say what by, and All clears it", async function () {
    this.timeout(180_000);
    await vscode.commands.executeCommand("vnoc.openTasks");
    const page = () => api.tasksPageDrawn().at(-1);
    await until("the page", () => page() !== undefined, 60_000);
    api.dispatch({ type: "select", id: "blog/store" }, "main");
    api.tasksPageClick("code:node");
    const said = () => JSON.stringify({ view: page()?.view, code: page()?.code, on: page()?.on, rows: page()?.rows.map((r) => r.number), message: page()?.message, session: api.session() }).slice(0, 900);
    await until("the List on blog/store", () => page()?.view === "list" && page()?.code === "node" && page()?.on === "On blog/store" && page()!.rows.some((r) => r.number === "1.1.2"), 60_000).catch((e) => {
      throw new Error(`${(e as Error).message}: the page last said ${said()}`);
    });
    assert.ok(!page()!.rows.some((r) => r.number === "2"), "a unit with nothing on the node is not listed");
    assert.ok(page()!.rows.some((r) => r.number === "1.1.3") && page()!.rows.some((r) => r.number === "3.2.3"), "what touches it is, with its parents above it, all unfolded");
    assert.strictEqual(page()!.rows.find((r) => r.number === "1.1.3")?.touch, "+ 1.1.3", "and each row says how it touches the node");
    api.tasksPageClick("code:all");
    await until("every task again", () => page()?.code === "all" && page()?.on === null && page()!.rows.some((r) => r.number === "2"), 60_000);
  });
});

// last: it moves the window's focus and opens the Tasks page
suite("one selection, shown in the TASKS tree", () => {
  const TASKS = () => api.tasksDrawn().at(-1);
  const rowOf = (id: string) => TASKS()?.rows.find((r) => r.id === id);
  const said = () => JSON.stringify({ selected: TASKS()?.selected, inView: TASKS()?.inView, filter: TASKS()?.filter, crumbs: TASKS()?.crumbs, rows: TASKS()?.rows.map((r) => `${r.number} ${r.open}`) });
  const shownAs = async (label: string, cond: () => boolean) => {
    try {
      await until(label, cond, 30_000);
    } catch (e) {
      throw new Error(`${(e as Error).message}: ${said()}`);
    }
  };

  test("a ghost of count_likes clicked on the canvas selects 1.1.3 in the TASKS tree, its parents unfolded, the row in view; the same from a row of the page; a focus it is outside of is cleared, one it is inside stays; *Your turn* gives way to All", async function () {
    this.timeout(180_000);
    const [likes, store, follows, count, save] = [await idOf("Add likes"), await idOf("Store likes"), await idOf("Follow users"), await idOf("count_likes"), await idOf("save_like")];
    const shown = () => TASKS()?.selected === count && rowOf(count)?.selected === true && rowOf(likes)?.open !== false && rowOf(store)?.open === true && TASKS()?.inView === true;
    const fold = async () => {
      api.taskSelect(null);
      api.tasksClick(`shut:${store}`);
      api.tasksClick(`shut:${likes}`);
      await shownAs("folded again", () => TASKS()?.selected === null && rowOf(count) === undefined);
    };
    if (!api.plannedShown()) await vscode.commands.executeCommand("vnoc.plannedHiddenButton");
    api.tasksClick("unfold");
    api.tasksClick("filter:all");
    await fold();
    api.dispatch({ type: "expand", ids: ["blog", "blog/store", "blog/store/likes.py"] });
    await until("the ghost card of count_likes", () => ghostIds(canvas()).includes(COUNT), 60_000);
    api.clickCard(COUNT);
    await shownAs("1.1.3 selected in the tree, unfolded and in view", shown);
    assert.strictEqual(rowOf(count)!.number, "1.1.3");
    // the same from a row of the Tasks page
    await vscode.commands.executeCommand("vnoc.openTasks");
    await until("the page's List", () => api.tasksPageDrawn().length > 0, 60_000);
    await fold();
    api.tasksPageClick(`row:${count}`);
    await shownAs("from the page's row", shown);
    // focused on Follow users: count_likes is outside it, so the focus goes to the top
    api.taskSelect(null);
    api.tasksClick(`focusrow:${follows}`);
    await shownAs("focused on Follow users", () => TASKS()?.crumbs.at(-1)?.includes("Follow users") === true);
    api.clickCard(COUNT);
    await shownAs("the focus cleared, and the row", () => TASKS()?.crumbs.length === 0 && shown());
    // focused on Add likes: inside, so the focus stays
    await fold();
    api.tasksClick(`focusrow:${likes}`);
    await shownAs("focused on Add likes", () => TASKS()?.crumbs.at(-1)?.includes("Add likes") === true && rowOf(likes) === undefined);
    api.tasksClick(`shut:${store}`);
    await shownAs("Store likes folded under the focus", () => rowOf(store)?.open === false);
    api.clickCard(COUNT);
    await shownAs("the row under the focus", () => TASKS()?.selected === count && rowOf(count)?.selected === true && TASKS()?.inView === true);
    assert.ok(TASKS()!.crumbs.at(-1)!.includes("Add likes"), "the focus stayed");
    api.tasksClick("focusclear");
    await shownAs("all tasks again", () => TASKS()?.crumbs.length === 0 && rowOf(likes) !== undefined);
    // *Your turn* does not hold count_likes: the list goes to All. save_like is selected first, so that the click is a new selection
    api.taskSelect(save);
    api.tasksClick("filter:turn");
    await shownAs("Your turn", () => TASKS()?.filter === "turn" && (TASKS()?.turn.length ?? 0) > 0);
    api.clickCard(COUNT);
    await shownAs("All, with the row", () => TASKS()?.filter === "all" && shown());
    assert.deepStrictEqual(api.webviewErrors(), [], "no page showed an error");
  });
});
