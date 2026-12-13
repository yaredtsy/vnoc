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
  for (const match of source.matchAll(/^export interface (\w+)[^{]*\{\n([\s\S]*?)\n\}/gm)) {
    const required = new Set<string>();
    const optional = new Set<string>();
    for (const line of match[2].split("\n")) {
      const property = /^ {2}(\w+)(\?)?:/.exec(line);
      if (property) (property[2] ? optional : required).add(property[1]);
    }
    found.set(match[1], { required, optional });
  }
  return found;
}

/** The interface of each object a golden holds below the one named: which key holds which, and whether it is a list. */
const NESTED: Record<string, Record<string, { type: string; list?: boolean }>> = {
  TasksTree: { rows: { type: "TaskRow", list: true } },
  TaskRow: { right: { type: "TaskRight" }, allows: { type: "TaskAllows" } },
  TaskAnswer: { task: { type: "TaskPanel" } },
  TaskPanel: { row: { type: "TaskRow" }, parts: { type: "TaskPart", list: true }, children: { type: "TaskRow", list: true }, dropped: { type: "TaskRow", list: true }, log: { type: "TaskLogEntry", list: true }, plan: { type: "TaskPlanSummary" }, widest: { type: "TaskWideRipple", list: true }, buttons: { type: "TaskButton", list: true }, touches: { type: "TaskTouch", list: true } },
  TaskButton: { ask: { type: "TaskAsk" } },
  TaskAsk: { choices: { type: "TaskChoice", list: true } },
  TasksTurn: { rows: { type: "TaskTurnRow", list: true } },
  TaskTurnRow: { buttons: { type: "TaskButton", list: true } },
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
  for (const name of ["TaskRow", "TaskRight", "TasksTree", "TaskLogEntry", "TaskPart", "TaskPanel", "TaskAnswer"]) assert.ok(declared.has(name), name);
  assert.ok(declared.get("TaskRow")!.required.has("has_children"));
  assert.ok(declared.get("TaskPanel")!.required.has("handover"));
});

test("task-tree.json is a TasksTree, every row a TaskRow", () => {
  const golden = read("task-tree.json");
  check("TasksTree", golden, "task-tree.json");
  assert.ok(golden.rows.length > 0);
  assert.deepEqual(problems, []);
  // the shapes the page draws: every kind of row, and every kind of right-side word, is in the golden
  assert.deepEqual([...new Set(golden.rows.map((r: any) => r.kind))].sort(), ["leaf", "part", "ripple", "unit"]);
  assert.ok(golden.rows.some((r: any) => r.right?.kind === "held") && golden.rows.some((r: any) => r.right?.kind === "needs") && golden.rows.some((r: any) => r.right?.kind === "proposed"));
});

test("the task-panel goldens are TaskAnswers, a TaskPanel in each", () => {
  for (const name of ["task-panel.json", "task-panel-parent.json", "task-panel-ripple.json", "task-panel-proposed.json"]) {
    const golden = read(name);
    check("TaskAnswer", golden, name);
    assert.ok(golden.task, `${name} has a task`);
  }
  assert.deepEqual(problems, []);
  assert.ok(read("task-panel-parent.json").task.children.length > 0, "a parent's panel has its children as rows");
  assert.ok(read("task-panel.json").task.log.length > 0, "a log entry is in a golden");
});

test("task-turn.json is a TasksTurn, every row a TaskTurnRow with its button", () => {
  const golden = read("task-turn.json");
  check("TasksTurn", golden, "task-turn.json");
  assert.deepEqual(problems, []);
  assert.equal(golden.count, golden.rows.length);
  assert.ok(golden.rows.every((r: any) => r.buttons.length > 0), "every row has a button");
});

test("a proposed unit's panel has its summary, its widest ripples, and every kind of button with what it asks", () => {
  const panel = read("task-panel-proposed.json").task;
  assert.equal(panel.plan.leaves > 0, true);
  assert.deepEqual(panel.buttons.map((b: any) => b.verb), ["approve", "approve-without", "send-back", "delete", "drop"]);
  assert.deepEqual(panel.buttons.map((b: any) => b.ask?.kind ?? null), [null, "pick", "line", "confirm", "line"]);
  assert.equal(panel.buttons.filter((b: any) => b.primary).length, 1, "the screen leads with one");
  assert.deepEqual(problems, []);
});
