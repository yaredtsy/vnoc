import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

// `tasks.ts` is types only, so what it declares is read from its source: every `export interface`, one property to a line, `name?: type;` optional. The Rust goldens are what the
// core answers (`crates/vnoc/tests/golden/task-tree.json`, `task-panel*.json`). For each object in them the test checks that every key the TypeScript type declares as required is there,
// and that no key is undeclared: the two cannot drift without this failing. What it cannot see is a key's type; the keys are the part that drifts.

const here = new URL(".", import.meta.url);
const declared = parseInterfaces(readFileSync(new URL("tasks.ts", here), "utf8"));

/** `Name -> { required, optional }` for each `export interface` of a source, from its properties written two spaces in. */
function parseInterfaces(source: string): Map<string, { required: Set<string>; optional: Set<string> }> {
  const found = new Map<string, { required: Set<string>; optional: Set<string> }>();
  for (const match of source.matchAll(/^export interface (\w+)( extends (\w+))?[^{]*\{\n([\s\S]*?)\n\}/gm)) {
    // `extends` takes the keys of the interface above it, which is written before it
    const base = match[3] ? found.get(match[3]) : undefined;
    const required = new Set<string>(base?.required);
    const optional = new Set<string>(base?.optional);
    for (const line of match[4].split("\n")) {
      const property = /^ {2}(\w+)(\?)?:/.exec(line);
      if (property) (property[2] ? optional : required).add(property[1]);
    }
    found.set(match[1], { required, optional });
  }
  return found;
}

/** The interface of each object a golden holds below the one named: which key holds which, and whether it is a list. */
const NESTED: Record<string, Record<string, { type: string; list?: boolean }>> = {
  TasksTree: { rows: { type: "TaskRow", list: true }, legend: { type: "TaskLegend" }, on: { type: "TaskOnNode" } },
  TaskLegend: { marks: { type: "TaskLegendMark", list: true }, roles: { type: "TaskLegendRole", list: true } },
  TaskRow: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" }, node: { type: "TaskNodeRef" }, bar: { type: "TaskBarPiece", list: true }, chips: { type: "TaskChip", list: true }, touch: { type: "TaskTouch" } },
  TaskAnswer: { task: { type: "TaskPanel" } },
  TaskPanel: { row: { type: "TaskRow" }, sections: { type: "TaskSections" }, children: { type: "TaskRow", list: true }, dropped: { type: "TaskRow", list: true }, log: { type: "TaskLogEntry", list: true }, plan: { type: "TaskPlanSummary" }, buttons: { type: "TaskButton", list: true } },
  TaskSections: { sent_back: { type: "TaskSentBack" }, handoff: { type: "TaskHandoffNote" }, write: { type: "TaskTouchRow", list: true }, reads: { type: "TaskTouchRow", list: true }, about: { type: "TaskTouchRow", list: true }, waits_for: { type: "TaskWaits" }, waited_for_by: { type: "TaskWaits" }, meets: { type: "TaskMeetRow", list: true }, rules: { type: "TaskRuleRow", list: true }, documents: { type: "TaskDocumentsBlock" }, fields: { type: "TaskFields" } },
  TaskDocumentsBlock: { docs: { type: "TaskDocRow", list: true } },
  TaskDocRow: { from: { type: "TaskDescribedFrom" } },
  TaskTouchRow: { node: { type: "TaskNodeRef" }, place: { type: "TaskPlace" }, implied: { type: "TaskImplied", list: true } },
  TaskMeetRow: { row: { type: "TaskRow" }, mine: { type: "TaskMeetMine" }, node: { type: "TaskNodeRef" } },
  TaskWaits: { flat: { type: "TaskRelation", list: true }, tree: { type: "TaskWaitRow", list: true } },
  TaskWaitRow: { row: { type: "TaskRow" }, reason: { type: "TaskReason" } },
  TaskRelation: { row: { type: "TaskRow" }, reason: { type: "TaskReason" } },
  TaskReason: { node: { type: "TaskNodeRef" } },
  TaskFields: { labels: { type: "TaskLabelRow", list: true }, made: { type: "TaskMade" }, skills: { type: "TaskSkillRow", list: true } },
  TaskButton: { ask: { type: "TaskAsk" } },
  TaskAsk: { choices: { type: "TaskChoice", list: true } },
  TasksTurn: { rows: { type: "TaskTurnRow", list: true } },
  TasksList: { on: { type: "TaskOnNode" }, crumbs: { type: "TaskCrumb", list: true }, bar: { type: "TaskBarPiece", list: true }, groups: { type: "TaskListGroup", list: true }, legend: { type: "TaskLegend" }, plan_hint: { type: "TaskPlanHint" } },
  TaskListGroup: { rows: { type: "TaskListRow", list: true } },
  TaskListRow: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" }, node: { type: "TaskNodeRef" }, bar: { type: "TaskBarPiece", list: true }, chips: { type: "TaskChip", list: true }, touch: { type: "TaskTouch" }, size: { type: "TaskSize" }, due: { type: "TaskDue" }, labels: { type: "TaskListLabel", list: true }, changed: { type: "TaskChanged" } },
  TaskTurnRow: { buttons: { type: "TaskButton", list: true } },
  TasksOverview: { crumbs: { type: "TaskCrumb", list: true }, legend: { type: "TaskLegend" }, plan_hint: { type: "TaskPlanHint" }, head: { type: "TaskOverviewHead" }, your_turn: { type: "TaskOverviewYourTurn" }, due: { type: "TaskOverviewDue" }, work: { type: "TaskOverviewWork" }, next_up: { type: "TaskOverviewNext" }, stuck: { type: "TaskOverviewStuck" }, busy: { type: "TaskOverviewBusy" }, lately: { type: "TaskOverviewLately" }, documents: { type: "TaskOverviewDocuments" } },
  TaskOverviewHead: { bar: { type: "TaskBarPiece", list: true } },
  TaskOverviewYourTurn: { rows: { type: "TaskTurnRow", list: true } },
  TaskOverviewDue: { rows: { type: "TaskOverviewDueRow", list: true } },
  TaskOverviewDueRow: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" }, node: { type: "TaskNodeRef" }, bar: { type: "TaskBarPiece", list: true }, chips: { type: "TaskChip", list: true }, due: { type: "TaskDue" } },
  TaskOverviewWork: { rows: { type: "TaskListRow", list: true }, drafts: { type: "TaskOverviewDrafts" } },
  TaskOverviewNext: { rows: { type: "TaskOverviewNextRow", list: true } },
  TaskOverviewNextRow: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" }, node: { type: "TaskNodeRef" }, bar: { type: "TaskBarPiece", list: true }, chips: { type: "TaskChip", list: true } },
  TaskOverviewStuck: { rows: { type: "TaskOverviewStuckRow", list: true } },
  TaskOverviewStuckRow: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" }, node: { type: "TaskNodeRef" }, bar: { type: "TaskBarPiece", list: true }, chips: { type: "TaskChip", list: true }, waits: { type: "TaskRef" } },
  TaskOverviewBusy: { rows: { type: "TaskOverviewBusyRow", list: true } },
  TaskOverviewBusyRow: { node: { type: "TaskNodeRef" } },
  TaskOverviewLately: { rows: { type: "TaskOverviewLatelyRow", list: true } },
  TaskOverviewLatelyRow: { task: { type: "TaskRef" } },
  TaskOverviewDocuments: { rows: { type: "TaskOverviewDocRow", list: true } },
  TasksOrder: { crumbs: { type: "TaskCrumb", list: true }, legend: { type: "TaskLegend" }, plan_hint: { type: "TaskPlanHint" }, head: { type: "TaskOrderHead" }, columns: { type: "TaskOrderColumn", list: true }, lanes: { type: "TaskOrderLane", list: true }, arrows: { type: "TaskOrderArrow", list: true }, selection: { type: "TaskOrderSelection" } },
  TaskOrderSelection: { of: { type: "TaskOrderPicked" } },
  TaskOrderLane: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" }, node: { type: "TaskNodeRef" }, bar: { type: "TaskBarPiece", list: true }, chips: { type: "TaskChip", list: true }, due: { type: "TaskDue" }, commits: { type: "TaskOrderCommit", list: true }, leaves: { type: "TaskOrderLeaf", list: true }, band: { type: "TaskOrderBandCell", list: true } },
  TaskOrderLeaf: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" }, node: { type: "TaskNodeRef" }, bar: { type: "TaskBarPiece", list: true }, chips: { type: "TaskChip", list: true }, outside: { type: "TaskOrderOutside", list: true } },
  TasksBacklog: { crumbs: { type: "TaskCrumb", list: true }, legend: { type: "TaskLegend" }, plan_hint: { type: "TaskPlanHint" }, head: { type: "TaskBacklogHead" }, lists: { type: "TaskBacklogList", list: true } },
  TaskBacklogList: { owner: { type: "TaskBacklogOwner" }, sections: { type: "TaskBacklogSection", list: true } },
  TaskBacklogSection: { rows: { type: "TaskBacklogRow", list: true } },
  TaskBacklogRow: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" }, node: { type: "TaskNodeRef" }, bar: { type: "TaskBarPiece", list: true }, chips: { type: "TaskChip", list: true }, size: { type: "TaskSize" }, due: { type: "TaskDue" }, labels: { type: "TaskListLabel", list: true }, changed: { type: "TaskChanged" }, about: { type: "TaskNodeRef", list: true } },
  TasksBoard: { crumbs: { type: "TaskCrumb", list: true }, legend: { type: "TaskLegend" }, plan_hint: { type: "TaskPlanHint" }, head: { type: "TaskBoardHead" }, columns: { type: "TaskBoardColumn", list: true }, lanes: { type: "TaskBoardLane", list: true }, proposed: { type: "TaskBoardProposed", list: true } },
  TaskBoardLane: { head: { type: "TaskListRow" }, cells: { type: "TaskBoardCell", list: true } },
  TaskBoardCell: { cards: { type: "TaskBoardCard", list: true } },
  TaskBoardCard: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" }, node: { type: "TaskNodeRef" }, bar: { type: "TaskBarPiece", list: true }, chips: { type: "TaskChip", list: true }, size: { type: "TaskSize" }, due: { type: "TaskDue" }, labels: { type: "TaskListLabel", list: true }, changed: { type: "TaskChanged" }, meets: { type: "TaskBoardMeet", list: true } },
  TaskBoardProposed: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" }, node: { type: "TaskNodeRef" }, bar: { type: "TaskBarPiece", list: true }, chips: { type: "TaskChip", list: true }, size: { type: "TaskSize" }, due: { type: "TaskDue" }, labels: { type: "TaskListLabel", list: true }, changed: { type: "TaskChanged" }, buttons: { type: "TaskButton", list: true } },
  TasksOnCode: { ghosts: { type: "TaskGhost", list: true }, marks: { type: "TaskNodeMarks", list: true } },
  TaskNodeMarks: { tasks: { type: "TaskMarkRow", list: true }, changes: { type: "TaskChange", list: true } },
  TaskNodes: { nodes: { type: "TaskLitNode", list: true } },
};

const problems: string[] = [];

function check(type: string, value: unknown, where: string): void {
  const shape = declared.get(type);
  if (!shape) return void problems.push(`${where}: tasks.ts declares no ${type}`);
  if (typeof value !== "object" || value === null || Array.isArray(value)) return void problems.push(`${where}: expected an object for ${type}`);
  const keys = Object.keys(value);
  for (const key of keys) if (!shape.required.has(key) && !shape.optional.has(key)) problems.push(`${where}: the golden has \`${key}\`, which ${type} does not declare`);
  for (const key of shape.required) if (!keys.includes(key)) problems.push(`${where}: ${type} requires \`${key}\`, which the golden does not have`);
  for (const [key, nested] of Object.entries(NESTED[type] ?? {})) {
    const child = (value as Record<string, unknown>)[key];
    if (child === undefined || child === null) continue;
    if (nested.list) (child as unknown[]).forEach((item, i) => check(nested.type, item, `${where}.${key}[${i}]`));
    else check(nested.type, child, `${where}.${key}`);
  }
}

const read = (name: string): any => JSON.parse(readFileSync(new URL(`../crates/vnoc/tests/golden/${name}`, here), "utf8"));

test("the parser reads what tasks.ts declares", () => {
  for (const name of ["TaskRow", "TaskRight", "TasksTree", "TaskLogEntry", "TaskSections", "TaskPanel", "TaskAnswer", "TaskLegend"]) assert.ok(declared.has(name), name);
  assert.ok(declared.get("TaskRow")!.required.has("has_children"));
  assert.ok(declared.get("TaskPanel")!.required.has("handover"));
});

test("task-tree.json is a TasksTree, every row a TaskRow", () => {
  const golden = read("task-tree.json");
  check("TasksTree", golden, "task-tree.json");
  assert.ok(golden.rows.length > 0);
  assert.deepEqual(problems, []);
  // the shapes the page draws: every kind of row, and every kind of right-side word, is in the golden
  assert.deepEqual([...new Set(golden.rows.map((r: any) => r.kind))].sort(), ["leaf", "parent"]);
  assert.ok(golden.rows.some((r: any) => r.right?.kind === "held") && golden.rows.some((r: any) => r.right?.kind === "needs") && golden.rows.some((r: any) => r.right?.kind === "proposed"));
});

test("task-tree-focus.json is a TasksTree under a focus: the focus's children at the top, and the path to it", () => {
  const golden = read("task-tree-focus.json");
  check("TasksTree", golden, "task-tree-focus.json");
  assert.deepEqual(problems, []);
  assert.deepEqual(golden.crumbs.map((c: any) => [c.text, c.project]), [["Miniblog", true], ["1 Add likes", false]]);
  assert.deepEqual(golden.rows.filter((r: any) => r.depth === 0).map((r: any) => [r.line, r.parent]), [["Store likes", null], ["Show them", null]]);
});

test("the answers about a node are a TasksTree and a TasksList whose rows say how they touch it", () => {
  const tree = read("task-tree-on-node.json");
  check("TasksTree", tree, "task-tree-on-node.json");
  const list = read("task-list-on-node.json");
  check("TasksList", list, "task-list-on-node.json");
  assert.deepEqual(problems, []);
  assert.equal(tree.on.words, "On blog/store");
  assert.deepEqual(tree.rows.filter((r: any) => r.touch).map((r: any) => r.touch.how), ["writes", "writes", "reads", "reads", "writes"]);
  assert.ok(tree.rows.some((r: any) => !r.touch), "a parent above a task that touches it has no touch of its own");
  assert.equal(list.on.count, tree.on.count);
});

test("the task-panel goldens are TaskAnswers, a TaskPanel in each", () => {
  for (const name of ["task-panel.json", "task-panel-waited.json", "task-panel-parent.json", "task-panel-list.json", "task-panel-proposed.json"]) {
    const golden = read(name);
    check("TaskAnswer", golden, name);
    assert.ok(golden.task, `${name} has a task`);
  }
  assert.deepEqual(problems, []);
  assert.ok(read("task-panel-parent.json").task.children.length > 0, "a parent's panel has its children as rows");
  assert.ok(read("task-panel.json").task.log.length > 0, "a log entry is in a golden");
  // every section the page draws has a value in some golden, so that its keys are checked against a real one
  const all = ["task-panel.json", "task-panel-waited.json", "task-panel-parent.json", "task-panel-list.json", "task-panel-proposed.json"].map((n) => read(n).task.sections);
  // (no panel golden has a note on the code, so none has a rule: the rules of one piece of work are documents now)
  for (const key of ["write", "reads", "waits_for", "waited_for_by", "meets"]) assert.ok(all.some((s) => (Array.isArray(s[key]) ? s[key] : s[key].flat).length > 0), `a golden has ${key}`);
  assert.ok(all.some((s) => s.documents.docs.some((d: any) => d.kind === "file" && d.text !== null) && s.documents.docs.some((d: any) => d.kind !== "file" && d.text === null)), "a golden has files and links of the documents");
  assert.ok(all.some((s) => s.documents.docs.some((d: any) => d.from !== null)), "a golden has a document that is from a task above");
  assert.ok(all.some((s) => s.documents.docs.some((d: any) => d.n === 1) && s.documents.docs.some((d: any) => d.page)), "a golden has its own documents numbered from 1, and a page");
});

test("the tree's legend has the nine marks and the five roles, a parent's row has its bar and every row its chips", () => {
  const golden = read("task-tree.json");
  assert.equal(golden.legend.marks.length, 9);
  assert.equal(golden.legend.roles.length, 5);
  assert.ok(golden.rows.some((r: any) => r.bar.length > 0), "a parent has its bar");
  assert.ok(golden.rows.every((r: any) => Array.isArray(r.chips)), "every row says its chips, none for a task that never changed hands");
});

test("task-turn.json is a TasksTurn, every row a TaskTurnRow with its button", () => {
  const golden = read("task-turn.json");
  check("TasksTurn", golden, "task-turn.json");
  assert.deepEqual(problems, []);
  assert.equal(golden.count, golden.rows.length);
  assert.ok(golden.rows.every((r: any) => r.buttons.length > 0), "every row has a button");
});

test("a proposed task's panel has its summary, and every kind of button with what it asks", () => {
  const panel = read("task-panel-proposed.json").task;
  assert.equal(panel.plan.leaves > 0, true);
  assert.deepEqual(panel.buttons.map((b: any) => b.verb), ["approve", "approve-without", "send-back", "delete", "drop"]);
  assert.deepEqual(panel.buttons.map((b: any) => b.ask?.kind ?? null), [null, "pick", "line", "confirm", "line"]);
  assert.equal(panel.buttons.filter((b: any) => b.primary).length, 1, "the screen leads with one");
  assert.deepEqual(problems, []);
});

test("the task-list goldens are TasksLists: every row a TaskListRow with its columns", () => {
  const before = problems.length;
  for (const name of ["task-list-view.json", "task-list-grouped.json"]) {
    const golden = read(name);
    check("TasksList", golden, name);
    assert.ok(golden.groups.length > 0, name);
  }
  assert.deepEqual(problems.slice(before), []);
  const all = read("task-list-view.json");
  const rows = all.groups.flatMap((g: any) => g.rows);
  // a task carries its date itself; below it a date is shown only because it is late
  assert.ok(rows.some((r: any) => r.due && r.due.from === null && r.due.mark === "late"));
  assert.ok(rows.some((r: any) => r.due && r.due.from !== null && r.due.mark === "late"));
  assert.ok(rows.some((r: any) => r.size.folder !== null) && rows.some((r: any) => r.size.folder === null));
  assert.ok(rows.some((r: any) => r.task_kind === "feature"));
  const grouped = read("task-list-grouped.json");
  assert.deepEqual(grouped.crumbs.map((c: any) => c.text), ["Miniblog", "1 Add likes"]);
  assert.ok(grouped.groups.every((g: any) => g.key !== "" && g.count === g.rows.length));
  // the types name every key the question can carry
  assert.ok(declared.get("TasksList")!.required.has("plan_hint") && declared.get("TaskListRow")!.required.has("size"));
});

test("task-on-code.json is a TasksOnCode and task-nodes.json a TaskNodes: ghosts placed, marks on real nodes, the nodes a task lights", () => {
  const onCode = read("task-on-code.json");
  check("TasksOnCode", onCode, "task-on-code.json");
  check("TaskNodes", read("task-nodes.json"), "task-nodes.json");
  assert.ok(onCode.ghosts.length > 0 && onCode.marks.length > 0);
  // every shape the page draws has a value in the golden, so its keys are checked against a real one
  assert.ok(onCode.ghosts.some((g: any) => g.implied) && onCode.ghosts.some((g: any) => g.who));
  assert.ok(onCode.marks.some((m: any) => m.tasks.some((t: any) => t.how === "reads")) && onCode.marks.some((m: any) => m.planned_words));
  assert.ok(onCode.marks.some((m: any) => m.changes.length > 0));
  // a ghost stands after its parent: a parent that is a ghost is before it in the list
  const at = new Map<string, number>(onCode.ghosts.map((g: any, i: number) => [g.id, i]));
  for (const g of onCode.ghosts) if (at.has(g.parent)) assert.ok(at.get(g.parent)! < at.get(g.id)!, g.id);
});

test("the task-order goldens are TasksOrders: lanes, columns and arrows with the keys the page draws", () => {
  const before = problems.length;
  for (const name of ["task-order.json", "task-order-hand.json", "task-order-outside.json", "task-order-chain.json", "task-order-folded.json", "task-order-opened.json"]) check("TasksOrder", read(name), name);
  assert.deepEqual(problems.slice(before), []);
  const top = read("task-order.json");
  assert.deepEqual(top.columns.map((c: any) => c.title), ["now", "then", "after that"]);
  assert.equal(top.head.chain_words, "the longest chain: 3 leaves");
  assert.equal(top.head.chain.length, top.head.chain_length);
  // every arrow joins two leaves of the lanes, and the leaves are in the order of their columns
  const leaves = new Map<string, any>(top.lanes.flatMap((l: any) => l.leaves).map((l: any) => [l.id, l]));
  for (const a of top.arrows) assert.ok(leaves.has(a.from) && leaves.has(a.to), a.sentence);
  for (const lane of top.lanes) assert.deepEqual(lane.leaves.map((l: any) => l.column), [...lane.leaves.map((l: any) => l.column)].sort((a: number, b: number) => a - b));
  assert.ok(top.lanes.some((l: any) => l.due !== null && l.commits.length > 0));
  assert.ok(read("task-order-hand.json").arrows.some((a: any) => a.by_hand && a.between));
  assert.ok(read("task-order-outside.json").lanes.some((l: any) => l.leaves.some((x: any) => x.outside.length > 0)));
  // a folded lane has no leaves, a band and its words; an arrow with a band for an end says how many needs it stands for
  const folded = read("task-order-folded.json");
  const bands = folded.lanes.filter((l: any) => !l.open);
  assert.equal(bands.length, 4, "likes has six leaves, no more than six: open; the four big tasks are folded");
  assert.ok(bands.every((l: any) => l.leaves.length === 0 && l.band.length > 0 && typeof l.summary === "string" && l.size > 6));
  assert.ok(folded.arrows.some((a: any) => a.from_band && a.to_band && a.count_words === "5 needs" && a.count === 5));
  assert.equal(folded.head.folded, 4);
  // a lane opened to its parts: its parts follow it one level down; a picked leaf says which lanes it is in
  const opened = read("task-order-opened.json");
  assert.ok(opened.lanes.some((l: any) => l.depth === 1) && opened.selection.lanes.length > 0 && opened.open.length > 4);
});

test("the task-backlog golden is a TasksBacklog: sections above the line, ideas ranked below it", () => {
  const before = problems.length;
  const golden = read("task-backlog.json");
  check("TasksBacklog", golden, "task-backlog.json");
  assert.deepEqual(problems.slice(before), []);
  const sections = golden.lists[0].sections;
  assert.deepEqual(sections.map((s: any) => s.key), ["proposed", "next"]);
  // the line is over the first section that is not above it, and over no other
  assert.deepEqual(sections.map((s: any) => s.line_above), [false, true]);
  const next = sections.find((s: any) => s.key === "next");
  assert.deepEqual(next.rows.map((r: any) => r.rank), [1, 2, 3]);
  assert.ok(next.rows.every((r: any) => r.idea && r.words === "not planned" && r.plan_it.startsWith("Plan task ")));
  assert.ok(next.rows.some((r: any) => r.about.length > 0));
  assert.ok(golden.lists[0].add_under !== null && golden.lists[0].owner.project);
});

test("the task-board goldens are TasksBoards: five columns, lanes of cells, the proposed line, and what a card meets", () => {
  const before = problems.length;
  for (const name of ["task-board.json", "task-board-leaves.json"]) check("TasksBoard", read(name), name);
  assert.deepEqual(problems.slice(before), []);
  const top = read("task-board.json");
  assert.deepEqual(top.columns.map((c: any) => c.key), ["todo", "doing", "needs-you", "review", "done"]);
  assert.deepEqual(top.columns.map((c: any) => c.yours), [false, false, true, true, false]);
  // every lane has a cell for each column, in the columns' order, and a card is in the cell of its own column
  for (const board of [top, read("task-board-leaves.json")]) {
    for (const lane of board.lanes) {
      assert.deepEqual(lane.cells.map((c: any) => c.column), board.columns.map((c: any) => c.key));
      for (const cell of lane.cells) for (const card of cell.cards) assert.equal(card.column, cell.column);
    }
    for (const column of board.columns) assert.equal(board.lanes.flatMap((l: any) => l.cells).filter((c: any) => c.column === column.key).reduce((n: number, c: any) => n + c.cards.length, 0), column.count, column.key);
  }
  assert.ok(top.proposed.length > 0 && top.proposed.every((p: any) => p.buttons.some((b: any) => b.verb === "approve") && p.words.startsWith("proposed")));
  const leaves = read("task-board-leaves.json");
  assert.ok(leaves.lanes.every((l: any) => l.head !== null));
  assert.ok(leaves.lanes.flatMap((l: any) => l.cells).flatMap((c: any) => c.cards).some((c: any) => c.waiting && c.right?.kind === "needs"));
});

test("the task-overview goldens are TasksOverviews: every part with the keys the page draws", () => {
  const before = problems.length;
  for (const name of ["task-overview.json", "task-overview-focused.json", "task-overview-stuck.json"]) check("TasksOverview", read(name), name);
  assert.deepEqual(problems.slice(before), []);
  const top = read("task-overview.json");
  const focused = read("task-overview-focused.json");
  // a part that has rows is in a golden, so that its keys are checked against a real one
  assert.ok(top.your_turn.rows.length > 0 && top.work.rows.length > 0 && top.next_up.rows.length > 0 && top.busy.rows.length > 0 && top.lately.rows.length > 0 && top.due.rows.length > 0);
  // Miniblog has nothing stuck (every leaf that waits waits for one that can move); the golden of a plan with a leaf that waits for a task nobody approved has the row
  assert.deepEqual([top.stuck.count, top.stuck.rows, top.stuck.empty], [0, [], "nothing is stuck"]);
  const stuck = read("task-overview-stuck.json");
  assert.ok(stuck.stuck.rows.length > 0 && stuck.stuck.rows.every((r: any) => r.waits !== null && r.text.startsWith("needs ") && typeof r.why === "string"));
  // a part has every row and no cut: the count is the rows
  for (const part of ["your_turn", "next_up", "stuck", "busy", "lately", "documents"]) assert.equal(top[part].rows.length, top[part].count, part);
  assert.ok(!("more" in top.lately) && !("more" in top.due));
  assert.equal(top.head.title, "Miniblog");
  assert.deepEqual(top.head.bar, top.head.bar.filter((p: any) => p.count > 0));
  assert.equal(focused.focus !== null, true);
  assert.deepEqual(focused.crumbs.map((c: any) => c.text), ["Miniblog", "1 Add likes"]);
  assert.equal(focused.head.title, "Add likes");
  // the types name every key a part can carry
  assert.ok(declared.get("TasksOverview")!.required.has("documents") && declared.get("TasksFrame")!.required.has("legend"));
});
