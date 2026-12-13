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
  /** which edits the commands allow on it now: a control is drawn where its edit is allowed, and nowhere else */
  allows: TaskAllows;
}

/** Which edits one task allows (`crates/vnoc/src/tasks/edit.rs`, `allows`): the core's answer, found by the rule the commands themselves use. */
export interface TaskAllows {
  /** a child may be added under it, and a task may be moved under it */
  add: boolean;
  /** its title may be edited */
  title: boolean;
  /** the why of its write may be edited */
  why: boolean;
  /** its `plan.md` may be edited */
  plan: boolean;
  /** it may be moved */
  moves: boolean;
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

/** What a button asks before it sends its verb (VS Code's input box at the top of the window; Escape cancels). `kind` says which: `line` (one line of words), `pick` (some of the task's children), `confirm` (one yes). */
export interface TaskAsk {
  kind: "line" | "pick" | "confirm";
  /** `line` and `pick`: the box's title; absent for `confirm` */
  title?: string;
  /** `line` and `pick`: what the box says */
  prompt?: string;
  /** `pick`: what may be picked */
  choices?: TaskChoice[];
  /** `confirm`: the question, and the button that says yes */
  text?: string;
  yes?: string;
}

/** One thing a pick offers: a task's id and its words. */
export interface TaskChoice {
  id: string;
  label: string;
}

/** One button of a task or of a row of *Your turn*: the verb it sends back, its words, whether the screen leads with it, and what is asked first. */
export interface TaskButton {
  /** `approve` · `approve-without` · `send-back` · `delete` · `drop`, and `look` (select the task: no verb of the store) */
  verb: string;
  label: string;
  primary: boolean;
  ask: TaskAsk | null;
}

/** What a proposed plan would do, counted by the core: `4 leaves · changes 6 nodes · creates 1 · reads 3`. */
export interface TaskPlanSummary {
  leaves: number;
  changes: number;
  creates: number;
  adds: number;
  removes: number;
  reads: number;
  /** the line to draw: a count of nothing is left out */
  text: string;
}

/** A ripple that reaches many nodes, shown above Approve. */
export interface TaskWideRipple {
  id: string;
  /** `1.2.1↳` */
  number: string | null;
  /** the leaf it hangs on */
  leaf: string;
  nodes: number;
  why: string | null;
  /** the line the plan gave for `wide-ripple` */
  said: string | null;
}

/** One touch of a task: what it does to a node, and why. */
export interface TaskTouch {
  /** `creates` · `changes` · `adds` · `removes` · `reads` */
  role: string;
  node: string;
  why: string | null;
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
  /** a proposed task: what the plan would do */
  plan: TaskPlanSummary | null;
  /** a proposed task: its ripples with the most nodes, widest first */
  widest: TaskWideRipple[];
  /** the verbs of yours the task has now, in the order they are drawn: the page draws these and only these */
  buttons: TaskButton[];
  /** its own title as written (a leaf's may be empty: its line is then its node's name) */
  title: string;
  /** its touches, each with the why `vnoc task edit --why --touch` changes */
  touches: TaskTouch[];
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

/** One thing that waits for you, as *Your turn* draws it. */
export interface TaskTurnRow {
  id: string;
  number: string | null;
  /** `proposed` · `review` · `question` · `proposal` */
  kind: "proposed" | "review" | "question" | "proposal";
  /** `◇` a plan · `◎` a review · `?` a question or a proposal */
  mark: string;
  line: string;
  /** what it is, in a few words: `a plan · 4 leaves · changes 6 nodes` */
  about: string;
  /** UTC, when it began to wait */
  since: string | null;
  /** how long it has waited: `18 min`, `2 h`, `3 days` */
  waited: string | null;
  /** the leaves that wait for this one */
  holds_up: number;
  /** what its button sends: `look` selects the task, and its panel has the verbs */
  buttons: TaskButton[];
}

/** `vnoc/tasksTurn`: everything that waits for you, the longest waiting first, and how many. */
export interface TasksTurn {
  store: boolean;
  /** the store's `rev` the rows were made from; 0 with no store */
  rev: number;
  /** with no store: what to say instead of rows */
  message: string | null;
  /** the number on the TASKS title and in the status bar */
  count: number;
  rows: TaskTurnRow[];
}

/** One reason a verb was refused, and the command that would work. */
export interface TaskRefusal {
  task: string | null;
  why: string;
  fix: string;
}

/** The verbs `vnoc/tasksDo` takes beside a button's: `add` (a child under the task), `edit` (its title, a why, its plan), `move` and `restore`. Every field but `verb` and `id` is for one verb. */
export interface TasksDoParams {
  verb: string;
  /** the task the verb is on; for `restore`, the trash entry */
  id: string;
  line?: string;
  without?: string[];
  title?: string;
  why?: string;
  body?: string;
  touch?: string;
  role?: string;
  node?: string;
  node_kind?: string;
  under?: string;
  before?: string;
  after?: string;
}

/** One entry of the trash, as *Restore a deleted plan…* lists it. */
export interface TrashRow {
  /** the entry's folder: what `restore` is given */
  entry: string;
  /** the unit that was deleted */
  id: string;
  line: string;
  /** how many tasks come back with it */
  tasks: number;
  /** UTC, when it was deleted */
  at: string;
  /** as the lists print it: `2026-12-01 10:15` */
  when: string;
  /** how long ago: `18 min`, `2 h`, `3 days` */
  ago: string;
}

/** `vnoc/tasksTrash`: what the trash holds, the newest first. */
export interface TasksTrash {
  store: boolean;
  /** with nothing to restore: what to say */
  message: string | null;
  rows: TrashRow[];
}

/** `vnoc/tasksDo`: what the command said, or every reason it was refused (nothing is written then). */
export interface TaskDoAnswer {
  ok: boolean;
  text: string;
  refusals: TaskRefusal[];
}

/** What the core sends (`vnoc/tasksChanged`): the store moved, or the code the rows were made against did. Ask again for what is shown. */
export interface TasksCoreNotifications {
  "vnoc/tasksChanged": { rev: number };
}
