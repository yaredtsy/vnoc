// The TASKS views, as the core answers them (`vnoc/tasks`, `vnoc/task`: `crates/vnoc/src/tasks/serve.rs`; docs/29-tasks/build/05 TK21). Types only, and nothing computed: a page draws these.
// A property the core may leave out (`skip_serializing_if`) is `?:`; every other is written one to a line, which is how `tasks.test.ts` reads them: it checks each against the Rust goldens
// (`crates/vnoc/tests/golden/task-*.json`), so a key one side has and the other has not fails there.

/** What a row is: a unit (what is worked and approved as one), a part of it, a leaf (one write), a ripple under its leaf. */
export type TaskRowKind = "unit" | "part" | "leaf" | "ripple";

/** The one thing on the right of a row: who has it, what it waits for, or that nobody approved the plan. */
export interface TaskRight {
  /** `held` · `needs` · `proposed` · `draft` */
  kind: "held" | "needs" | "proposed" | "draft";
  text: string;
}

/** One task as a row of the tree, and as the head of its panel. */
export interface TaskRow {
  id: string;
  number: string | null;
  /** the row it hangs under; null for a unit */
  parent: string | null;
  depth: number;
  kind: TaskRowKind;
  /** `◇` proposed · `○` ready · `⊘` waiting · `◐` doing · `?` needs you · `◎` review · `✓` done · `◌` draft · `✕` dropped */
  mark: string;
  /** the word the brief says: `ready`, `waiting`, `needs you`, … */
  state: string;
  /** a leaf's role: `+` creates · `✎` changes · `⊕` adds to · `−` removes; null for a leaf that writes nothing */
  role: string | null;
  /** a leaf: the node it writes (its title, if it has one); a part: its title; a ripple: `ripple · with · 0 of 4` */
  line: string;
  right: TaskRight | null;
  /** a unit or a part: the leaves done and all of them (the dropped not counted); null on a leaf and a ripple */
  done: number | null;
  all: number | null;
  /** a unit or a part: how many of the tasks directly under it were dropped */
  dropped: number;
  /** something is under it that a row is made of: the page may unfold it */
  has_children: boolean;
  held_by: string | null;
}

/** `vnoc/tasks`: the units, each with what is under it, depth first. */
export interface TasksTree {
  /** false: there is no store, and `rows` is empty */
  store: boolean;
  /** the store's `rev` the rows were made from; 0 with no store */
  rev: number;
  /** with no store: what to say instead of rows */
  message: string | null;
  rows: TaskRow[];
  /** units that were dropped: they are no row, and have no parent row to count them */
  dropped: number;
  /** what is wrong in the files, as `vnoc task list` says it */
  problems: string[];
}

/** One record of a task's log. */
export interface TaskLogEntry {
  id: string;
  /** UTC, as written: `2026-12-01T10:44:00Z` */
  at: string;
  /** as the lists print it: `2026-12-01 10:44` */
  when: string;
  by: string;
  /** the record's type: `note`, `state`, `claim`, `handoff`, … */
  kind: string;
  /** what it says, without its type */
  text: string;
}

/** One part of the brief as the text lays it out: its name (`WRITE`, `CHECK`, …) and its lines. */
export interface TaskPart {
  name: string;
  lines: string[];
}

/** One task as its panel draws it. */
export interface TaskPanel {
  /** its own row (depth 0): the number, the mark, the line, the state, who has it */
  row: TaskRow;
  /** the tasks above it, from the top, as one line */
  under: string | null;
  /** what `▶` copies */
  handover: string;
  /** what the left side says: `plan.md`, and for a leaf with none its `why` */
  words: string | null;
  /** every part of the brief as `vnoc task show --json` gives them: not drawn, the page draws `parts` */
  brief: Record<string, unknown>;
  /** the brief's parts as lines, in the brief's order, without PLAN and without UNDER IT */
  parts: TaskPart[];
  /** a parent: the tasks directly under it, as rows */
  children: TaskRow[];
  /** a parent: the ones that were dropped */
  dropped: TaskRow[];
  /** oldest first */
  log: TaskLogEntry[];
  /** the lines of the log that were not read */
  log_problems: string[];
}

/** `vnoc/task`: the panel of one task, or none (no store, or no task with this id any more). */
export interface TaskAnswer {
  store: boolean;
  message: string | null;
  task: TaskPanel | null;
}

/** What the core sends (`vnoc/tasksChanged`): the store moved, or the code the rows were made against did. Ask again for what is shown. */
export interface TasksCoreNotifications {
  "vnoc/tasksChanged": { rev: number };
}
