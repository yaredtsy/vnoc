// The TASKS views, as the core answers them (`vnoc/tasks`, `vnoc/task`: `crates/vnoc/src/tasks/serve.rs`; docs/29-tasks/build/05 TK21). Types only, and nothing computed: a page draws these.
// A property the core may leave out (`skip_serializing_if`) is `?:`; every other is written one to a line, which is how `tasks.test.ts` reads them: it checks each against the Rust goldens
// (`crates/vnoc/tests/golden/task-*.json`), so a key one side has and the other has not fails there.

/** What a row is: a parent (a task with tasks under it), or a leaf (one write, or none). */
export type TaskRowKind = "parent" | "leaf";

/** The one thing on the right of a row: who has it, what it waits for, or that nobody approved the plan. */
export interface TaskRight {
  /** `check` · `held` · `needs` · `proposed` · `draft` */
  kind: "check" | "held" | "needs" | "proposed" | "draft";
  text: string;
}

/** A node as the page draws its name: the kind's icon and colour, then the name; the full address is the tooltip. */
export interface TaskNodeRef {
  /** `blog/store/likes.py::save_like` */
  address: string;
  /** the last piece: `save_like`, `likes.py` */
  name: string;
  /** `function` · `class` · `file` · `folder`: from the code for a node that is there, `node-kind` for a ghost */
  kind: string;
}

/** How many leaves of a parent are in one state: one piece of its bar. */
export interface TaskBarPiece {
  /** the state's word: `done`, `doing`, … */
  state: string;
  mark: string;
  count: number;
}

/** A small count with its mark. */
export interface TaskChip {
  /** `↩` */
  mark: string;
  count: number;
  /** what it counts, for its tooltip: `changed hands 2 times` */
  words: string;
}

/** A parent outside its limit of children: a dim count after its name, with its tooltip. The core says it (`wide`, `single`); the page draws it quiet: no colour, no sign. */
export interface TaskChildCount {
  /** the tasks under it that are not dropped: a draft counts */
  count: number;
  situation: "wide" | "single";
  /** `7 children: the limit is 2–5` */
  words: string;
}

/** One task as a row of the tree, and as the head of its panel. */
export interface TaskRow {
  id: string;
  number: string | null;
  /** the row it hangs under; null for a task at the top of the rows */
  parent: string | null;
  depth: number;
  kind: TaskRowKind;
  /** `◇` proposed · `○` ready or reserved (a claim holds it, and nobody has started it) · `⊘` waiting · `◐` doing · `?` needs you · `◎` review · `✓` done · `◌` draft · `✕` dropped */
  mark: string;
  /** the word the brief says: `ready`, `waiting`, `needs you`, … */
  state: string;
  /** a leaf's role: `+` creates · `✎` changes · `⊕` adds to · `−` removes; null for a leaf that writes nothing */
  role: string | null;
  /** a leaf: the node it writes (its title, if it has one); a part: its title */
  line: string;
  /** what the task does, in one line: its own, or the one of the nearest task above it. The core picks it (`tasks/told.rs`); the page only draws it */
  description: string | null;
  /** the task above that says it, when it is not the task's own */
  description_from: TaskDescribedFrom | null;
  /** the icon of the task's kind (a codicon's name): its table's, or a plain one for a word with no table; null for a task with no kind. The core picks it (`tasks/kinds.rs`) */
  kind_icon: string | null;
  right: TaskRight | null;
  /** a parent: the leaves done and all of them (the dropped not counted); null on a leaf */
  done: number | null;
  all: number | null;
  /** a parent: how many of the tasks directly under it were dropped */
  dropped: number;
  /** something is under it that a row is made of: the page may unfold it */
  has_children: boolean;
  /** a leaf with no title of its own: the node its line names, with its kind */
  node: TaskNodeRef | null;
  /** a parent: how many of the leaves under it are in each state, in the bar's order (the dropped are not counted) */
  bar: TaskBarPiece[];
  /** small counts with their mark: `↩ 1`, the times it changed hands */
  chips: TaskChip[];
  /** a parent outside its limit of children; absent for a task inside it, a leaf, and a plain list */
  children?: TaskChildCount;
  held_by: string | null;
  /** of the task held and of its started leaf, when nothing was heard of it for ten minutes: `quiet for 40 min`; absent otherwise, and on a task that is only reserved */
  quiet?: string;
  /** which edits the commands allow on it now: a control is drawn where its edit is allowed, and nowhere else */
  allows: TaskAllows;
  /** in an answer about a node: how this task touches it; absent on the rows above such a task, and in every other answer */
  touch?: TaskTouch;
}

/** The task a description comes from, when it is not the task's own: its id, to select it, and its title (`from 1.2 Store likes`). */
export interface TaskDescribedFrom {
  id: string;
  title: string;
}

/** How a task touches the node an answer is about (`screens/02` §8), said by the core. */
export interface TaskTouch {
  /** `writes` · `reads` · `about` */
  how: "writes" | "reads" | "about";
  /** the role's mark (`✎`), `·` for a read, `○` for an idea */
  mark: string;
  /** what the row says: `✎ 1.1.2` · `· reads 1.2.1` · `· about 1.4` */
  words: string;
  /** the node of the touch, as a tree id: the node asked about, or one inside it */
  node: string;
}

/** What an answer about a node says of it: what it is filtered by, and how many tasks touch it. */
export interface TaskOnNode {
  /** the node, as a tree id */
  node: string;
  /** `On blog/feed.py::rank_posts`: what the list is filtered by; the page draws it with a ✕ */
  words: string;
  /** how many tasks touch it */
  count: number;
  /** *nothing planned here*, when none does */
  none: string | null;
}

/** Which edits one task allows (`crates/vnoc/src/tasks/edit.rs`, `allows`): the core's answer, found by the rule the commands themselves use. */
export interface TaskAllows {
  /** a child may be added under it, and a task may be moved under it */
  add: boolean;
  /** its title may be edited */
  title: boolean;
  /** its description may be edited */
  description: boolean;
  /** the why of one of its reads may be edited (`--why --touch <node>`): a write has none */
  why: boolean;
  /** who does it may be set (`--assigned`): on any task */
  assigned: boolean;
  /** whether it writes no code may be set (`--no-code`): on any task */
  no_code: boolean;
  /** one of its documents may be written, marked `always` or taken away (`edit --doc`): on any task */
  documents: boolean;
  /** it may be moved */
  moves: boolean;
}

/** One state mark with its words. */
export interface TaskLegendMark {
  mark: string;
  /** `proposed`, `ready`, …: the word a row's state has */
  state: string;
  words: string;
}

/** One role mark with its words. */
export interface TaskLegendRole {
  mark: string;
  /** `creates`, `changes`, … */
  role: string;
  words: string;
}

/** What `?` in the head of TASKS lists: the nine marks of a state and the five of a role, each with its words. */
export interface TaskLegend {
  marks: TaskLegendMark[];
  roles: TaskLegendRole[];
}

/** `vnoc/tasks`: the tasks under the top, or under the focus, each with what is under it, depth first. */
export interface TasksTree {
  /** false: there is no store, and `rows` is empty */
  store: boolean;
  /** the store's `rev` the rows were made from; 0 with no store */
  rev: number;
  /** with no store, or a focus with nothing under it: what to say instead of rows */
  message: string | null;
  /** the task the rows are under; null is the whole tree */
  focus: string | null;
  /** the focus that was asked for is not in the plan any more: these are the rows of the whole tree */
  focus_gone: string | null;
  /** what the path starts with: the top task's title, else the folder the project is in */
  project: string;
  /** from the top to the focus, the focus last; empty with no focus */
  crumbs: TaskCrumb[];
  rows: TaskRow[];
  /** tasks directly under the top, or under the focus, that were dropped: they are no row, and have no parent row to count them */
  dropped: number;
  /** what is wrong in the files, as `vnoc task list` says it */
  problems: string[];
  /** the marks and the roles with their words: the same words every surface uses */
  legend: TaskLegend;
  /** asked about a node: what the rows are filtered by; absent in the whole tree */
  on?: TaskOnNode;
}

/** What `vnoc/tasks` is asked: none is the whole tree. */
export interface TasksTreeParams {
  /** only the open tasks that touch this node (a tree id: a file or a folder counts everything in it, a class its methods), each with its parents and how it touches */
  node?: string;
  /** only what is under this task; none is the whole tree */
  focus?: string;
}

/** What `vnoc/tasksTurn` is asked: none is everything that waits for you. */
export interface TasksTurnParams {
  /** only what waits at or under this task */
  focus?: string;
}

/** A date as the List draws it: the day, its short form, and where it holds from. */
export interface TaskDue {
  /** `2026-12-20` */
  day: string;
  /** `Dec 20` */
  short: string;
  /** `late` · `due soon`; null for a date that is neither */
  mark: string | null;
  /** the title of the task above that carries the date; null when the task carries it itself */
  from: string | null;
  /** the parent whose date is earlier, when this task's own is after it (*due after Add likes (Dec 20)*) */
  after: { task: string; day: string; short: string } | null;
  /** the line, said whole by the core: `Dec 20`, `Dec 20 · late`, `Dec 30 · after Add likes (Dec 20)` */
  text: string;
  /** the hover: where the date holds from: `due 2026-12-20, from Add likes` */
  title: string;
}

/** How big a task is: computed from what is under it, never typed. */
export interface TaskSize {
  /** a parent: the leaves under it (the dropped not counted); a leaf: 1 */
  leaves: number;
  /** the distinct nodes those leaves write */
  nodes: number;
  /** the distinct files those nodes are in */
  files: number;
  /** a leaf: the folder of its node */
  folder: string | null;
  /** what the column says: `7 nodes · 5 files`, or the leaf's folder */
  text: string;
}

/** The newest record of any log under a task. */
export interface TaskChanged {
  /** `2026-12-01T09:30:00Z` */
  at: string;
  /** how long ago: `18 min ago`, `yesterday`, `1 Dec` */
  words: string;
}

/** One label of a task. */
export interface TaskListLabel {
  key: string;
  value: string;
}

/** One row of the List: the tree's row, with the columns of the table. */
export interface TaskListRow extends TaskRow {
  size: TaskSize;
  /** its date, where it is drawn: on the task that carries it, and below it only when late */
  due: TaskDue | null;
  /** the task's own word for it (feature, bug) */
  task_kind: string | null;
  labels: TaskListLabel[];
  changed: TaskChanged | null;
  /** false for a parent that is only there because something under it was found */
  matched: boolean;
}

/** A head with its count, and the rows under it. At *the plan* there is one group, with no title. */
export interface TaskListGroup {
  key: string;
  title: string;
  count: number;
  rows: TaskListRow[];
}

/** One step of the path from the top to the focus. */
export interface TaskCrumb {
  id: string;
  number: string | null;
  title: string;
  /** `1 Add likes`: as the brief says a task above */
  text: string;
  /** the top task: the page says *All tasks* in its place */
  project: boolean;
  /** this task is outside its limit of children: a dim count after its name; absent otherwise */
  children?: TaskChildCount;
}

/** What a plan is, and the line to hand an agent, said where there are no tasks. */
export interface TaskPlanHint {
  lines: string[];
  copy: string;
}

/** What `vnoc/tasksList` is asked. */
export interface TasksListParams {
  /** only what is under this task; none is *All tasks* */
  focus?: string;
  /** title, number, id, node name, label */
  search?: string;
  /** `plan` · `state` · `file` · `who` · `kind` · `label:<key>` · `due` */
  group?: string;
  sort?: { by: "number" | "task" | "state" | "who" | "size" | "due" | "kind" | "changed"; desc?: boolean };
  /** `all`: every level as a tree · `leaves` */
  show?: "all" | "leaves";
  /** only the open tasks that touch this node (a tree id), each saying how */
  node?: string;
}

/** What every view of the Tasks page says before its own parts: where it is, what the project is called, the files' problems and the legend. The page's head is drawn from the one that is showing. */
export interface TasksFrame {
  /** false: there is no store, and the view has nothing to draw but `message` */
  store: boolean;
  rev: number;
  /** what the head says at the top, as a title (the first piece of the path when focused): the top task's title when the plan has one, else the project's folder */
  project: string;
  /** the top task is outside its limit of children: a dim count after the project's name (the top has no row of its own at the top); absent otherwise */
  project_children?: TaskChildCount;
  /** with no store, or no task: what to say instead of rows */
  message: string | null;
  plan_hint: TaskPlanHint | null;
  /** the top task (the project's), where `+` puts a new task; null when the plan has none, or several */
  top: string | null;
  /** the focus as the core has it; null at *All tasks* */
  focus: string | null;
  /** the focus the page asked for is not in the plan any more: the view is at *All tasks* */
  focus_gone: string | null;
  /** from the top to the focus, the focus last; empty at *All tasks* */
  crumbs: TaskCrumb[];
  /** what is wrong in the files, as `list` says it */
  problems: string[];
  /** the quiet line over the view that opens them: `2 problems in the files`; null when there are none */
  problems_line: string | null;
  legend: TaskLegend;
  /** the day *late* and *due soon* were computed against */
  today: string;
}

/** `vnoc/tasksList`: the List, ready to draw. The core searched, grouped and sorted it. */
export interface TasksList extends TasksFrame {
  /** `6 leaves · 1 doing · 1 review` */
  summary: string;
  bar: TaskBarPiece[];
  /** the tasks under the focus, before a search */
  total: number;
  /** with a search: how many rows it found */
  found: number | null;
  group: string;
  show: string;
  sort: string | null;
  /** the keys of the labels under the focus: what *group by a label* may name */
  label_keys: string[];
  groups: TaskListGroup[];
  /** asked about a node: what the rows are filtered by; absent otherwise */
  on?: TaskOnNode;
}

/** What `vnoc/tasksOverview` is asked. */
export interface TasksOverviewParams {
  /** only what is under this task; none is the project */
  focus?: string;
}

/** The head of the Overview: what is in focus, how big it is, and where it stands. */
export interface TaskOverviewHead {
  /** the focus's title; at the top the project's name */
  title: string;
  /** `3 tasks · 10 leaves`, or inside a task `6 leaves · 5 nodes · 3 files` */
  size: string;
  /** the counts by state, in the bar's words: `3 done · 1 doing · 2 ready` */
  counts: string;
  /** the one bar: the same as the List's, on every level */
  bar: TaskBarPiece[];
  leaves: number;
}

/** A task named by where it is: for a link. */
export interface TaskRef {
  id: string;
  number: string | null;
  line: string;
}

/** *Your turn* under the focus: every row, longest waiting first. `count` is how many there are, as the box's head says. */
export interface TaskOverviewYourTurn {
  count: number;
  rows: TaskTurnRow[];
  /** the words to say when there is none */
  empty: string | null;
  /** what the box shows, in what order, and what a click does: the core's words, whole, also when the box is empty (the `?` of its head) */
  about: string;
}

/** A task that is late or due soon, with its line of the due date. */
export interface TaskOverviewDueRow extends TaskRow {
  due: TaskDue;
  /** `late` · `due soon` */
  when: "late" | "due soon";
}

/** *Late · due soon*: nothing is drawn when there is none. */
export interface TaskOverviewDue {
  count: number;
  late: number;
  soon: number;
  rows: TaskOverviewDueRow[];
  /** what the box shows, in what order, and what a click does: the core's words, whole, also when the box is empty (the `?` of its head) */
  about: string;
}

/** Drafts, as one line. */
export interface TaskOverviewDrafts {
  count: number;
  /** `3 drafts, not planned yet` */
  text: string;
  /** where its click goes: `backlog` for ideas (drafts that are children of a task), `list` otherwise */
  to: "backlog" | "list";
}

/** The work: a card for each task directly under the focus, those in work first, then the proposed. */
export interface TaskOverviewWork {
  /** the cards there are (every one is in `rows`) */
  count: number;
  rows: TaskListRow[];
  drafts: TaskOverviewDrafts | null;
  empty: string | null;
  /** what the box shows, in what order, and what a click does: the core's words, whole, also when the box is empty (the `?` of its head) */
  about: string;
}

/** A ready leaf, and how many wait for it. */
export interface TaskOverviewNextRow extends TaskRow {
  waited_by: number;
  /** `2 wait for it`; empty when none does */
  words: string;
}

export interface TaskOverviewNext {
  count: number;
  rows: TaskOverviewNextRow[];
  empty: string | null;
  /** what the box shows, in what order, and what a click does: the core's words, whole, also when the box is empty (the `?` of its head) */
  about: string;
}

/** A leaf that will not move unless someone acts, and what would move it. */
export interface TaskOverviewStuckRow extends TaskRow {
  /** the task the words name (the plan to approve, the draft to plan, the dropped task): a click on the words selects it */
  waits: TaskRef | null;
  /** what would move it, in words: `needs your yes on Follow users` */
  text: string;
  /** why the leaf waits for it, in the panel's words: `reads Post +1` */
  why: string;
  /** since when it has waited (UTC) */
  since: string | null;
  /** `40 min` */
  waited: string | null;
}

export interface TaskOverviewStuck {
  count: number;
  rows: TaskOverviewStuckRow[];
  empty: string | null;
  /** what the box shows, in what order, and what a click does: the core's words, whole, also when the box is empty (the `?` of its head) */
  about: string;
}

/** A node that two or more open tasks meet on. */
export interface TaskOverviewBusyRow {
  node: TaskNodeRef;
  /** the file a click opens; null for a folder */
  file: string | null;
  count: number;
  /** `2 tasks` */
  words: string;
  /** which tasks: `1.2.2 · 3` */
  title: string;
}

export interface TaskOverviewBusy {
  count: number;
  rows: TaskOverviewBusyRow[];
  empty: string | null;
  /** what the box shows, in what order, and what a click does: the core's words, whole, also when the box is empty (the `?` of its head) */
  about: string;
}

/** One line of a log: when, who, what. */
export interface TaskOverviewLatelyRow {
  /** UTC, as written */
  at: string;
  /** how long ago: `18 min ago`, `yesterday`, `1 Dec` */
  words: string;
  by: string;
  /** `approved`, `finished`, … */
  what: string;
  task: TaskRef;
  /** the line whole: `you approved 1 Add likes` */
  text: string;
}

export interface TaskOverviewLately {
  count: number;
  rows: TaskOverviewLatelyRow[];
  empty: string | null;
  /** what the box shows, in what order, and what a click does: the core's words, whole, also when the box is empty (the `?` of its head) */
  about: string;
}

/** A document of the focus or of a task above it. */
export interface TaskOverviewDocRow {
  /** `plan` (the focus's own `plan.md`) · `path` (a file of the project) · `url` (a page outside it) */
  kind: "plan" | "path" | "url";
  at: string;
  name: string | null;
  /** what it is: the document's why, or the first line of a plan */
  why: string;
  /** whose it is: `this task`, `the project`, or the title of the task above */
  from: string;
  from_id: string;
  /** an `.html` page */
  html: boolean;
}

export interface TaskOverviewDocuments {
  count: number;
  rows: TaskOverviewDocRow[];
  empty: string | null;
  /** what the box shows, in what order, and what a click does: the core's words, whole, also when the box is empty (the `?` of its head) */
  about: string;
}

/** `vnoc/tasksOverview`: where the project, or the task in focus, stands, ready to draw. Every part, count, order and word is the core's. */
export interface TasksOverview extends TasksFrame {
  head: TaskOverviewHead;
  your_turn: TaskOverviewYourTurn;
  due: TaskOverviewDue;
  work: TaskOverviewWork;
  next_up: TaskOverviewNext;
  stuck: TaskOverviewStuck;
  busy: TaskOverviewBusy;
  lately: TaskOverviewLately;
  documents: TaskOverviewDocuments;
}

// ---------------------------------------------------------------------------------------------------------------------------------- the Order (TK34a)

/** What `vnoc/tasksOrder` is asked. */
export interface TasksOrderParams {
  /** only what is under this task; none is the project */
  focus?: string;
  /** the leaf the page picked: the answer has its chain (`selection`). Not with an `arrow` */
  leaf?: string;
  /** the arrow the page picked, by its two ends (a leaf, or a folded lane's task): the answer has the chain before its start and after its end */
  arrow?: { from: string; to: string };
  /** the lanes (task ids) the page opened by hand. A lane in neither list is as the core first draws it: open when it has 6 leaves or fewer (TK34d) */
  open?: string[];
  /** the lanes the page folded by hand */
  folded?: string[];
  /** *open all* or *fold all*: every lane, at every level, but the ones listed */
  all?: "open" | "fold";
}

/** What the answer's `selection` is the chain of: the leaf or the arrow that was asked. */
export interface TaskOrderPicked {
  leaf?: string;
  arrow?: { from: string; to: string };
}

/** The chain of what the page picked (TK34c), made by the core: every leaf the picked one waits for and what those wait for, every leaf that waits for it and so on, and the arrows between them. */
export interface TaskOrderSelection {
  of: TaskOrderPicked;
  /** the leaves of the chain, the picked ones among them. Over every need, folded or not */
  leaves: string[];
  /** the arrows drawn between them */
  arrows: { from: string; to: string }[];
  /** the lanes that have a leaf on the chain, at every level: a folded one lights as a whole */
  lanes: string[];
}

/** A column of the Order: its number and its word (*now*, *then*, *after that*, *after that +1*). */
export interface TaskOrderColumn {
  index: number;
  title: string;
}

/** A task a leaf waits for that is not under the focus. */
export interface TaskOrderOutside {
  id: string;
  number: string | null;
  /** `2 Follow users` */
  line: string;
  /** `reads Post, which 2.1 creates` */
  reason: string;
}

/** A leaf in its lane: the row, and where it stands in the order. */
export interface TaskOrderLeaf extends TaskRow {
  column: number;
  /** how many leaves wait for this one (the same count as *next up*) */
  waited_for: number;
  /** `3 wait for it`; null for none */
  waited_words: string | null;
  /** on the longest chain */
  chain: boolean;
  outside: TaskOrderOutside[];
}

/** A commit point on a lane: where the work will be saved. */
export interface TaskOrderCommit {
  number: number;
  task: string;
  /** the leaf that closes it: the last of its leaves in the lane */
  after: string;
  after_number: string | null;
  message: string;
  /** `commit 1: after 1.1.3` */
  text: string;
}

/** How many leaves of a folded lane stand in one column. */
export interface TaskOrderBandCell {
  column: number;
  count: number;
}

/** A lane: a task one level under the focus, with its leaves in the order they can be done; or, when an open lane of more than 6 leaves has parts, one of its parts, one `depth` lower, right after it. */
export interface TaskOrderLane extends TaskRow {
  /** 0 for a lane under the focus; 1 for its parts */
  depth: number;
  /** open: its leaves are cards. Folded: only its `band` and `summary` */
  open: boolean;
  /** how many leaves are in it, folded or not */
  size: number;
  /** its date, as the List says it */
  due: TaskDue | null;
  commits: TaskOrderCommit[];
  /** none for a folded lane; for a lane that shows its parts, only the leaves that are in no part */
  leaves: TaskOrderLeaf[];
  /** a folded lane: how many leaves stand in each column that has any */
  band?: TaskOrderBandCell[];
  /** a folded lane, in words: `55 leaves · 1 ready now · waits on 4 Search the blog (5)` */
  summary?: string;
}

/** A need between two leaves, with its reason; or, where either end is in a folded lane, the needs between two ends: one arrow for the pair. */
export interface TaskOrderArrow {
  /** the leaf that is waited for; the lane's task when its lane is folded (`from_band`) */
  from: string;
  /** the leaf that waits; the lane's task when its lane is folded (`to_band`) */
  to: string;
  /** the end is a folded lane's band, not a card */
  from_band: boolean;
  to_band: boolean;
  /** the needs it stands for: 1 between two cards */
  count: number;
  /** `5 needs`; only on an arrow that has a band for an end and stands for more than one need */
  count_words?: string;
  /** the lane that shows the end (the lane itself for a band) */
  from_lane: string;
  to_lane: string;
  /** from one lane to another */
  between: boolean;
  /** given by hand (`vnoc task need`): drawn dashed */
  by_hand: boolean;
  /** `ghost` · `giver` · `typed` */
  kind: string;
  /** the one waited for is closed */
  met: boolean;
  /** on the longest chain */
  chain: boolean;
  /** `reads save_like, which 1.1.2 creates`; for an arrow of many needs, the first one's with `+n` */
  reason: string;
  /** the whole: `1.2.1 reads save_like, which 1.1.2 creates` */
  sentence: string;
}

/** The head of the Order. */
export interface TaskOrderHead {
  title: string;
  /** `3 lanes · 11 leaves`, and ` · 4 folded` when some are: of everything, folded or not */
  size: string;
  leaves: number;
  /** how many lanes are folded, at every level */
  folded: number;
  /** in leaves; 0 when nothing waits for anything */
  chain_length: number;
  /** `the longest chain: 4 leaves`, or `nothing waits for anything` */
  chain_words: string;
  /** the leaves of the chain, first to last */
  chain: string[];
}

/** `vnoc/tasksOrder`: what comes after what, ready to draw. Every lane, column, arrow, reason and count is the core's. */
export interface TasksOrder extends TasksFrame {
  head: TaskOrderHead;
  columns: TaskOrderColumn[];
  /** the lanes, parts right after the lane they are parts of */
  lanes: TaskOrderLane[];
  /** the lanes that are open (task ids): the ones the page opened and the ones the core did */
  open: string[];
  arrows: TaskOrderArrow[];
  /** what to say when there is no lane */
  empty: string | null;
  /** the chain of the leaf or arrow the ask picked; not in an answer to an ask that picked nothing */
  selection?: TaskOrderSelection;
}

// ---------------------------------------------------------------------------------------------------------------------------------- the Backlog (TK34b)

/** What `vnoc/tasksBacklog` is asked. */
export interface TasksBacklogParams {
  /** only the list of this task, when it has tasks under it; none is the project */
  focus?: string;
}

/** One row of a Backlog section: the task as the List draws it, and what the Backlog adds. */
export interface TaskBacklogRow extends TaskListRow {
  /** an idea: its place among the ideas, from 1 */
  rank: number | null;
  /** a draft directly under the top task: it may be dragged */
  idea: boolean;
  /** `not planned` for an idea, else how big the plan is: `3 leaves` */
  words: string;
  /** the nodes an idea is about (`~`) */
  about: TaskNodeRef[];
  /** the line that hands an idea to an agent to plan, to copy; null for what is planned */
  plan_it: string | null;
  /** a dropped task: why */
  why: string | null;
}

/** A section of a list: IN WORK · PROPOSED · NEXT · DROPPED · DONE. */
export interface TaskBacklogSection {
  key: "in_work" | "proposed" | "next" | "dropped" | "done";
  /** `IN WORK` · `PROPOSED` · `NEXT` · `DROPPED` · `DONE` */
  title: string;
  /** `2 tasks · 7 leaves`, `a plan: your yes`, `drag to rank` */
  note: string | null;
  count: number;
  /** the line is drawn over this section */
  line_above: boolean;
  /** drawn folded: what is finished or dropped */
  folded: boolean;
  rows: TaskBacklogRow[];
  /** what to say when there is no row */
  empty: string | null;
}

/** The top task a list is of. */
export interface TaskBacklogOwner {
  id: string;
  title: string;
  /** the project's own task */
  project: boolean;
}

/** One ranked list: the sections of one top task. */
export interface TaskBacklogList {
  /** null: the plan has no task with tasks under it */
  owner: TaskBacklogOwner | null;
  /** *+ Add an idea…* puts a draft under this task (`vnoc/tasksDo` `add`); null when there is none */
  add_under: string | null;
  /** why there is no *+ Add an idea…* */
  add_refused: string | null;
  sections: TaskBacklogSection[];
}

/** The head of the Backlog. */
export interface TaskBacklogHead {
  title: string;
  /** `2 in work · 1 proposed · 3 ideas` */
  counts: string;
  ideas: number;
}

/** `vnoc/tasksBacklog`: what to do next, ready to draw. Every section, row, rank and word is the core's; a drag sends `move`. */
export interface TasksBacklog extends TasksFrame {
  head: TaskBacklogHead;
  lists: TaskBacklogList[];
  /** what to say when there is no list */
  empty: string | null;
}

// ---------------------------------------------------------------------------------------------------------------------------------- the Board (TK35a)

/** What `vnoc/tasksBoard` is asked. */
export interface TasksBoardParams {
  /** only what is under this task; none is the project */
  focus?: string;
  /** `cards`: a card for each task one level under the focus (the default) · `leaves`: every leaf under it, in rows by the focus's children */
  show?: "cards" | "leaves";
}

/** A column of the Board: *Todo · Doing · Needs you · Review · Done*. */
export interface TaskBoardColumn {
  /** `todo` · `doing` · `needs-you` · `review` · `done` */
  key: string;
  title: string;
  /** how many cards are in it, in every lane */
  count: number;
  /** *Needs you* and *Review* wait for a person: the page tints them */
  yours: boolean;
  /** what an empty column says */
  empty: string;
}

/** Another card whose leaves meet this one's. */
export interface TaskBoardMeet {
  id: string;
  number: string | null;
  /** the addresses of the nodes they meet on */
  nodes: string[];
}

/** One card: the List's row, in the column of its state. */
export interface TaskBoardCard extends TaskListRow {
  column: string;
  /** in *Todo*, and not ready: drawn dim, with what it waits for (`right`) */
  waiting: boolean;
  /** the other cards on the Board that write a node this one writes: a hover lights them */
  meets: TaskBoardMeet[];
}

/** The cards of one lane in one column. */
export interface TaskBoardCell {
  column: string;
  cards: TaskBoardCard[];
}

/** A row of the Board: with `show: leaves` one for each child of the focus that is a parent; with `show: cards` one with no head. */
export interface TaskBoardLane {
  /** the task that heads the lane; null for the one lane of cards, and for the leaves that stand directly under the focus */
  head: TaskListRow | null;
  /** one cell for each column, in the columns' order */
  cells: TaskBoardCell[];
}

/** A proposed task, as one line under the columns. */
export interface TaskBoardProposed extends TaskListRow {
  /** `proposed by claude-c · 4 leaves` */
  words: string;
  /** *Approve*, where the verb works: the panel's button */
  buttons: TaskButton[];
}

/** The head of the Board. */
export interface TaskBoardHead {
  title: string;
  /** `3 tasks · 10 leaves` */
  size: string;
  show: "cards" | "leaves";
}

/** `vnoc/tasksBoard`: where the work is, ready to draw, read only. Every column, card, word and count is the core's; the page moves nothing. */
export interface TasksBoard extends TasksFrame {
  head: TaskBoardHead;
  columns: TaskBoardColumn[];
  lanes: TaskBoardLane[];
  /** the proposed line */
  proposed: TaskBoardProposed[];
  /** what to say when there is nothing under the focus to put on the Board */
  empty: string | null;
}

// ---------------------------------------------------------------------------------------------------------------------------------- tasks on the code (TK25a)

/** What `vnoc/tasksOnCode` is asked. */
export interface TasksOnCodeParams {
  /** only what is in this node (a tree id) and the node itself; none is the whole project */
  under?: string;
}

/** A node a plan will make, placed: where it stands in the structure's own tree, and what its row and its card say. A ghost is never code (`screens/02` §7). */
export interface TaskGhost {
  /** its tree id: its address, as a node's is */
  id: string;
  /** the tree id of the node it stands under (`/` is the opened folder): a node of the code, or a ghost that is before it in the list */
  parent: string;
  /** `folder` · `file` · `class` · `function` */
  kind: string;
  name: string;
  /** where its file or folder is, from the opened folder (a node's `path` in the structure); `qualname`: for a class or a function, its name in the file */
  path: string;
  qualname: string | null;
  /** `planned`, until a ghost is on a branch or in an experiment */
  state: string;
  /** the leaf that creates it: `1.1.2`; none when nothing creates it and nothing writes into it */
  number: string | null;
  /** the words of its row and the second line of its card: `planned · 1.1.2 · claude-A`; one nothing creates: `created by 1.1.1` */
  words: string;
  who: string | null;
  /** what it is for: the description of the leaf that creates it, its own or the one above it */
  description: string | null;
  /** the leaf, as `vnoc/task` takes it */
  task: string | null;
  /** no leaf creates it */
  implied: boolean;
  /** the numbers of the leaves that read it, and of those that wait for it */
  read_by: string[];
  waited_by: string[];
}

/** One open task on a node of the code: a line of its `▣ n`. */
export interface TaskMarkRow {
  task: string;
  number: string | null;
  /** the touch's role: `creates` · `changes` · `adds` · `removes` · `reads` · `about` */
  role: string;
  /** `+` · `✎` · `⊕` · `−` · `·` · `○` */
  mark: string;
  /** how the task has the node: `writes` · `reads` · `about` */
  how: string;
  /** the state's word, and its mark */
  state: string;
  state_mark: string;
  /** what the node's mark says in one line: the leaf's description when it writes the node (its own, or the one above it); the why of the read otherwise */
  line: string | null;
}

/** A leaf that changes, adds to or removes a node: said on the node itself. */
export interface TaskChange {
  /** `✎` · `⊕` · `−` */
  mark: string;
  number: string | null;
  task: string;
}

/** What the plan says of a node that is in the code. */
export interface TaskNodeMarks {
  /** the node's tree id */
  id: string;
  /** `▣ n`: its open tasks, every role, a read too; each task once */
  count: number;
  /** one line for each, the tasks that write first */
  tasks: TaskMarkRow[];
  /** the leaves that change it, add to it or remove it */
  changes: TaskChange[];
  /** an open leaf removes it: the row is struck through */
  removed: boolean;
  /** a folder or a file: how many things a plan will make in it, each one that stands under code */
  planned: number;
  /** `+2 planned`; none when there is nothing */
  planned_words: string | null;
}

/** `vnoc/tasksOnCode`: what the plan puts on the code, ready to draw. Where a ghost stands, what a mark counts and says are the core's. */
export interface TasksOnCode {
  /** whether there is a store at all */
  store: boolean;
  /** the store's `rev` this was made from */
  rev: number;
  /** every ghost, each after the one it stands under; put each after its parent's real children, in this order */
  ghosts: TaskGhost[];
  /** every node of the code with something to say, by id */
  marks: TaskNodeMarks[];
}

/** What `vnoc/taskNodes` is asked. */
export interface TaskNodesParams {
  id: string;
}

/** A node a task lights on the canvas. */
export interface TaskLitNode {
  /** its tree id */
  id: string;
  kind: string;
  /** a ghost: not in the code yet */
  ghost: boolean;
  /** what the leaf does to it: `+` · `✎` · `⊕` · `−` */
  mark: string;
  /** the leaf that lights it, and its number */
  task: string;
  number: string | null;
}

/** `vnoc/taskNodes`: the nodes a task lights on the canvas (the lens): what it writes, for a parent everything under it; not what it only reads. */
export interface TaskNodes {
  store: boolean;
  /** the task asked for; none when the store has no such task */
  task: string | null;
  /** where it is in the plan: the ids of the tasks above it, from the top */
  path: string[];
  /** `ring` (a leaf: its node, ringed and brought into view) or `fit` (a parent: the canvas fits its nodes) */
  mode: string;
  /** the node to ring and bring into view, in `ring` mode */
  ring: string | null;
  nodes: TaskLitNode[];
}

/** What a surface drew of the plan on the code, read back from the page for the extension's test suite: the ghosts it draws, the nodes that show a mark, and on the canvas what the lens did. */
export interface OnCodeDrawn {
  surface: "sidebar" | "canvas";
  /** the ghost rows of the structure, in the list's order with their depth, or the ghost cards of the canvas */
  ghosts: { id: string; depth: number; words: string }[];
  /** the nodes that show a mark: `▣ n` (and the lines it opens to, as drawn), a struck-through name, `✎ 1.2.2`, `+2 planned` */
  marks: { id: string; count: number; removed: boolean; changes: string[]; planned: string | null; lines: string[] }[];
  /** the canvas only: the selected task's lens as drawn; null while no task is selected, and on the sidebar */
  lens: { task: string; mode: string; lit: string[]; ringed: string | null; dimmed: string[] } | null;
}

/** One record of a task's log. */
export interface TaskLogEntry {
  id: string;
  /** UTC, as written: `2026-12-01T10:44:00Z` */
  at: string;
  /** how long ago, as the screen says it: `12 min ago` */
  when: string;
  by: string;
  /** the record's type: `note`, `state`, `claim`, `handoff`, … */
  kind: string;
  /** what it says, without its type */
  text: string;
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
  /** `approve` · `approve-without` · `send-back` · `delete` · `drop` · `accept-<of>` · `refuse-<of>` (your answer to a proposal, `of` = `renamed` | `replanned`), and `look` (select the task: no verb of the store) */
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

/** What it was sent back with, while nothing has answered it. */
export interface TaskSentBack {
  by: string;
  /** how long ago: `12 min ago` */
  when: string;
  text: string;
}

/** What a holder left when it handed the task back. */
export interface TaskHandoffNote {
  by: string;
  when: string;
  /** why it was handed back: `out-of-context`, … */
  why: string;
  next: string | null;
  tried: string | null;
  watch_out: string | null;
}

/** Where a node is: *here*, *planned* (and by which task), planned by a task that is *dropped*, or *nowhere*. */
export interface TaskPlace {
  /** `here` · `planned` · `dropped` · `nowhere` */
  kind: string;
  /** `here`, `planned`, `planned 1.1.1`, a read's `planned 1.1.1 · waits for it`, `nowhere` */
  text: string;
}

/** One touch: what the task does to a node. A read has a why; a write has none, the task's description says it. */
export interface TaskTouchRow {
  /** `creates` · `changes` · `adds` · `removes` · `reads` · `about` */
  role: string;
  /** the role as a word: `creates` · `changes` · `adds to` · `removes` · `reads` · `is about` */
  word: string;
  /** `+` · `✎` · `⊕` · `−` · `·` · `○` */
  mark: string;
  node: TaskNodeRef;
  /** the file the node is in; null for a file or a folder */
  file: string | null;
  /** a read's why; none for the task's own write */
  why: string | null;
  place: TaskPlace;
  /** a write into a new file or folder that no task creates, the outermost first: its path, drawn as code, and the core's words about it (*does not exist yet: create it if it is not there*) */
  implied: TaskImplied[];
  /** the why may be edited here (`edit --why --touch`): on a read, never on a write */
  edit: boolean;
}

/** A new file or folder that no task creates: its path and what is said of it. */
export interface TaskImplied {
  path: string;
  says: string;
}

/** Why a task waits for another, or is waited for by it, in a few words: *reads* `save_like`. */
export interface TaskReason {
  words: string;
  node: TaskNodeRef | null;
  /** how many other reasons there are between the same two tasks */
  more: number;
}

/** A task that is waited for, or that waits, as a task row with its reason. */
export interface TaskRelation {
  row: TaskRow;
  reason: TaskReason;
}

/** A line of a block of waits that is a task of its own: its row with its reason. */
export interface TaskWaitRow extends TaskRelation {
  kind: "row";
}

/**
 * Tasks grouped by where they are (docs/29-tasks/screens/02 §6): the group's own task as a row, how many of the listed tasks are in it (at any depth), the core's words for it (`10 wait for this`, `waits for 3 of it`), and
 * its items one level down, made the same way.
 */
export interface TaskWaitGroup {
  kind: "group";
  row: TaskRow;
  count: number;
  words: string;
  items: TaskWaitItem[];
}

export type TaskWaitItem = TaskWaitRow | TaskWaitGroup;

/** A block of the panel's waits: grouped by where the tasks are (`tree`, rows first, then groups), and the same tasks in a line (`flat`), for the switch. The count at the block's name is the flat list's. */
export interface TaskWaits {
  tree: TaskWaitItem[];
  flat: TaskRelation[];
}

/** What the task panel keeps for the workspace, in the extension's own state: how its *waits for* and *waited for by* are drawn, one choice for both blocks. */
export interface TaskPanelState {
  waits: "tree" | "flat";
}

/** Where a rule comes from, as data: the page makes a link of it. */
export type TaskRuleSource =
  /** the task whose `rules.md` it is (the project's, one above, or its own): the link selects it */
  | { kind: "task"; id: string }
  /** the node a note is on, and its file (null for a folder): the link opens the file, until the canvas can reveal the node */
  | { kind: "node"; address: string; file: string | null };

/** A rule: a note on the code (one rule of as many lines as its body), and where it is from. */
export interface TaskRuleRow {
  /** every line, none blank: the page draws the first, and the rest when it is clicked */
  lines: string[];
  /** `the project`, a task's title, `this task`, or the address of the node a note is on */
  from: string;
  source: TaskRuleSource;
}

/**
 * One document of a task, drawn (`build/06` DOC1): a file of a task's folder, a file of the repository or a page outside it. The core says everything the viewer needs to act: its place, whether it is the task's own or from
 * above, whether it is a page, whether it is `always`. The page draws it and chooses nothing.
 */
export interface TaskDocRow {
  /** its place among the task's own documents, from 1: what a drag sends (`edit --doc <name> --at <n>`); null for one from a task above */
  n: number | null;
  /** a file of a task's folder · a file of the repository · a page outside it */
  kind: "file" | "path" | "url";
  /** what it is called: its line's `name`, else its file's name, else where it is */
  name: string;
  /** the file's name, a path in the repository, or a page outside it */
  at: string;
  /** what the core is given to act on it (mark it, place it, take it away): its file's name, or its line's `name`. Null when the screen cannot act on it: it is from a task above, or it is a path or a url with no name */
  doc: string | null;
  /** the whole text of a file that is the task's own or marked `always`; for a page, the page, for the tab that opens it. Null for what is only named */
  text: string | null;
  /** how many lines `text` has (0 for none) */
  lines: number;
  /** it reaches everything under its task */
  always: boolean;
  why: string | null;
  /** the task above it is from; null when it is the task's own */
  from: TaskDescribedFrom | null;
  /** a line names it and it is not in the folder */
  missing: boolean;
  /** a page for people (`.html`): shown live in the sandboxed viewer, and **Open** shows it in a tab */
  page: boolean;
}

/** A page for people of a task, as a tab opens it (`build/06` FR9): a file of the folder of task `id` (`file`), or a file of the repository (`path`) that a document of task `id` points at. */
export type TaskPageRef = { id: string; file: string; path?: undefined } | { id: string; path: string; file?: undefined };

/** The documents of a task, as one block, in their order: its own, numbered, then the ones above it marked `always` or that a pointer names (the top first). */
export interface TaskDocumentsBlock {
  docs: TaskDocRow[];
  /** names in its `docs` that no task above has a document called */
  unknown: string[];
}

export interface TaskLabelRow {
  key: string;
  value: string;
}

export interface TaskSkillRow {
  name: string;
  because: string;
}

/** Who made the task, and when. */
export interface TaskMade {
  by: string;
  when: string;
  /** how: `plan`, `add`, … */
  how: string;
}

/** The small facts: id, kind, labels, who made it and when, the skills that hold, who it is assigned to, and whether it writes no code. */
export interface TaskFields {
  id: string;
  /** your word for it: `feature`, `bug` */
  kind: string | null;
  /** its icon (a codicon's name) and what its table says it is for: null for a task with no kind; a word with no table has the plain icon and no words */
  kind_icon: string | null;
  kind_description: string | null;
  labels: TaskLabelRow[];
  made: TaskMade | null;
  skills: TaskSkillRow[];
  /** who does it: `you`, or an agent's name; the task's own, or the nearest above it */
  assigned: string | null;
  /** the task above that says it, when it is not the task's own */
  assigned_from: TaskDescribedFrom | null;
  /** the kind whose table says it, when it is not written on a task */
  assigned_kind: string | null;
  /** it writes no code: only when it is `true` */
  no_code: boolean;
  /** the task above that says it, when it is not the task's own */
  no_code_from: TaskDescribedFrom | null;
  /** the kind whose table says it, when it is not written on a task */
  no_code_kind: string | null;
  /** the other lines the walk gives the task (`review`, `branch`, `experiment`, `reviewers`), each with where it is from */
  lines: TaskFieldLine[];
  /** what the kinds on the way up say to do, the top first, each with its source */
  instructions: TaskInstructionRow[];
}

/** One line the walk gives a task: its name, its words, and where it is from (a task above, a kind, or both). */
export interface TaskFieldLine {
  /** `review` · `branch` · `experiment` · `reviewers` */
  name: string;
  text: string;
  from: TaskDescribedFrom | null;
  kind: string | null;
}

/** One instruction of a kind, with its source. */
export interface TaskInstructionRow {
  text: string;
  kind: string;
  /** the task above whose kind it is; null when it is the task's own */
  from: TaskDescribedFrom | null;
}

/** Every section of the panel's Brief tab, in the order of `screens/02` §6: the page draws each that has something. */
export interface TaskSections {
  /** a proposed change that waits for your yes, each as the brief's line says it */
  proposed: string[];
  /** somebody else started this leaf and did not finish it: the brief's line */
  started: string | null;
  sent_back: TaskSentBack | null;
  handoff: TaskHandoffNote | null;
  /** what changed in what it was planned against */
  changed_since: string[];
  /** one line: what the task does, its own or the one above it */
  description: string | null;
  /** the task above that says it, when it is not the task's own */
  description_from: TaskDescribedFrom | null;
  /** what the task writes, apart from what it reads */
  write: TaskTouchRow[];
  reads: TaskTouchRow[];
  /** the nodes a draft is about: neither written nor read */
  about: TaskTouchRow[];
  waits_for: TaskWaits;
  waited_for_by: TaskWaits;
  /** what the leaves under the task meet outside it, a row for each meeting (information: no wait comes from one) */
  meets: TaskMeetRow[];
  /** the command */
  check: string | null;
  /** `check ✗ 1 failed`: the task is finished, and the check did not pass */
  check_failed?: string;
  rules: TaskRuleRow[];
  documents: TaskDocumentsBlock;
  fields: TaskFields;
}

/** The leaf under a task that meets another: its id, to select it, its number and what it is called. */
export interface TaskMeetMine {
  id: string;
  number: string | null;
  line: string;
}

/** One meeting of two tasks on a node, from the side of the task the panel is about. */
export interface TaskMeetRow {
  /** the leaf outside, as a task row */
  row: TaskRow;
  /** the leaf under the task that meets it; null when the task is that leaf */
  mine: TaskMeetMine | null;
  node: TaskNodeRef;
  /** the situation's name: `both-change` */
  name: string;
  /** its words: *both change it* */
  words: string;
}

/** How many rows each block of a panel has: the number at the block's name. The core counts. */
export interface TaskPanelCounts {
  write: number;
  reads: number;
  about: number;
  waits_for: number;
  waited_for_by: number;
  meets: number;
  /** a parent: the tasks under it that are not dropped */
  under: number;
  dropped: number;
  /** the rule notes */
  rules: number;
  /** the files, the paths and pages, and the pointers that name nothing */
  documents: number;
}

/** One task as its panel draws it. */
export interface TaskPanel {
  /** its own row (depth 0): the number, the mark, the line, the state, who has it */
  row: TaskRow;
  /** the tasks above it, from the top, as one line */
  under: string | null;
  /** what `▶` copies */
  handover: string;
  /** who has it, in words: `claude-A has it`, `nobody has it` for an open leaf; null for what nobody takes (a part, a finished task) */
  holder: string | null;
  /** every part of the brief as `vnoc task show --json` gives them: not drawn , the page draws `sections` */
  brief: Record<string, unknown>;
  /** what a person reads, in the order of the panel: made by the core from the brief's data */
  sections: TaskSections;
  /** how many rows each block has, for the number at its name */
  counts: TaskPanelCounts;
  /** what the agent reads: the text `vnoc task show <id>` prints, whole */
  agent_brief: string;
  /** its size, as the brief's last line says it: `612 tokens (est.)` */
  agent_size: string;
  /** a parent: the tasks directly under it, as rows */
  children: TaskRow[];
  /** a parent: the ones that were dropped */
  dropped: TaskRow[];
  /** a proposed task: what the plan would do */
  plan: TaskPlanSummary | null;
  /** the verbs of yours the task has now, in the order they are drawn: the page draws these and only these */
  buttons: TaskButton[];
  /** its own title as written (a leaf's may be empty: its line is then its node's name) */
  title: string;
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
  /** `proposed` · `review` · `question` · `proposal` · `assigned` */
  kind: "proposed" | "review" | "question" | "proposal" | "assigned";
  /** `◇` a plan · `◎` a review · `?` a question or a proposal · `▸` a task assigned to you */
  mark: string;
  /** the state word the mark has, so that it is coloured as any row's: `proposed`, `review`, `needs you` */
  state: string;
  line: string;
  /** what it is, in a few words: `a plan · 4 leaves · changes 6 nodes` */
  about: string;
  /** UTC, when it began to wait */
  since: string | null;
  /** how long it has waited: `18 min`, `2 h`, `3 days` */
  waited: string | null;
  /** the leaves that wait for this one */
  holds_up: number;
  /** a proposal: what would change, each word with what it says now, one line each */
  words?: string[];
  /** what its buttons send: `look` selects the task, and its panel has the verbs; a proposal has your yes and your no */
  buttons: TaskButton[];
}

/** `vnoc/tasksTurn`: everything that waits for you, the longest waiting first, and how many. */
export interface TasksTurn {
  store: boolean;
  /** the store's `rev` the rows were made from; 0 with no store */
  rev: number;
  /** with no store: what to say instead of rows */
  message: string | null;
  /** the number on the TASKS title and in the status bar: everything that waits, whatever `rows` were asked under */
  count: number;
  rows: TaskTurnRow[];
}

/** One reason a verb was refused, and the command that would work. */
export interface TaskRefusal {
  task: string | null;
  why: string;
  fix: string;
}

/** The verbs `vnoc/tasksDo` takes beside a button's: `add` (a child under the task), `edit` (its title, its description, the why of a read, its plan), `move` and `restore`. Every field but `verb` and `id` is for one verb. */
export interface TasksDoParams {
  verb: string;
  /** the task the verb is on; for `restore`, the trash entry */
  id: string;
  /** `send-back`: the line; `drop`: the why; `refuse-<of>`: why not */
  line?: string;
  without?: string[];
  title?: string;
  /** `add`: what the new task does, in one line; `edit`: its new description (empty takes it away) */
  description?: string;
  /** `edit`: the new why of the read named by `touch` */
  why?: string;
  body?: string;
  /** `edit`: the whole new `rules.md`; empty takes the rules away */
  rules?: string;
  touch?: string;
  role?: string;
  node?: string;
  node_kind?: string;
  /** `add` of an idea about a node (`New Task Here…`): the node; with an empty `id` the idea is a draft under the plan's top task */
  about?: string;
  under?: string;
  before?: string;
  after?: string;
  /** `edit` of a document: what `TaskDocRow.doc` says (its file's name, or its line's `name`), and what is done to it: `text` writes it whole, `always` marks it, `at` places it, `remove` takes it away */
  doc?: string;
  text?: string;
  always?: boolean;
  at?: number;
  remove?: boolean;
}

/** What the viewer does to one of a task's own documents: marks it `always` or not, puts it at a place among the task's own (`1` is first: the core's `--at`), or takes it away (the host asks first). */
export type TaskDocChange = { always: boolean } | { at: number } | { remove: true };

/** One entry of the trash, as *Restore a deleted plan…* lists it. */
export interface TrashRow {
  /** the entry's folder: what `restore` is given */
  entry: string;
  /** the task that was deleted */
  id: string;
  line: string;
  /** how many tasks come back with it */
  tasks: number;
  /** UTC, when it was deleted */
  at: string;
  /** how long ago: `18 min ago`, `yesterday`, `1 Dec` */
  when: string;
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

/** What the Tasks page keeps for the workspace, in the extension's own state and never in the store: the view, the focus, the group, the sort, the columns it hides and the rows it has unfolded. */
export interface TasksPageState {
  /** the view on the bar: the Overview, the List, the Board, the Order, the Backlog */
  view: "overview" | "list" | "board" | "order" | "backlog";
  /** the window's one focus, the TASKS tree's and the page's; null: *All tasks*. Set by `taskFocus`, never by `tasksPageState` */
  focus: string | null;
  /** `plan` · `state` · `file` · `who` · `kind` · `label:<key>` · `due` */
  group: string;
  show: "all" | "leaves";
  sort: { by: string; desc: boolean } | null;
  /** the columns hidden: `who`, `size`, `due`, `kind`, `changed` (number, task and state stay) */
  hidden: string[];
  /** the rows unfolded, by id */
  open: string[];
  /** `code ▾`: which code the views follow: all of it, what is under the canvas's focus, or the selected node */
  code: "all" | "focus" | "node";
  /** the Order's lanes the page opened or folded by hand, for each focus (`""` is the project): what the core is asked with. A lane in neither list is as the core first draws it */
  order: Record<string, OrderFolds>;
  /** the Board's `cards · leaves`: a card for each task one level under the focus, or for each leaf in rows by the focus's children */
  board: "cards" | "leaves";
  /** the panel beside the views, as wide as its left edge was dragged, in px; null until it is (`build/06` DOC1). The page holds it between its least and the most that leaves the List its room */
  panel: number | null;
}

/** What the page changed of the Order's lanes under one focus: *open all* / *fold all*, the lanes opened by hand and the lanes folded by hand. */
export interface OrderFolds {
  all: "open" | "fold" | null;
  open: string[];
  folded: string[];
}

/** One card of the Board as the page drew it. */
export interface BoardDrawnCard {
  id: string;
  number: string | null;
  line: string;
  column: string;
  /** a parent's card (it has a `⌖`) */
  parent: boolean;
  /** drawn dim: a card in *Todo* that waits */
  dim: boolean;
  /** the words of its right side: who has it, or what it waits for */
  right: string | null;
  /** lit by the hover on a card that meets it */
  lit: boolean;
  /** the ids of the cards the core says it meets (`meets` of its answer), as the page holds them for a hover */
  meets: string[];
  selected: boolean;
}

/** The Board as the page drew it, read back from the page for the extension's test suite. */
export interface BoardDrawn {
  /** `cards` · `leaves`, as the head shows it */
  show: "cards" | "leaves";
  size: string;
  /** the columns, in the order they stand: their words and count, and whether the page tinted them */
  columns: { key: string; title: string; count: number; yours: boolean; tinted: boolean; empty: string | null }[];
  /** the lanes: the words of the head of each (null where it has none), and the cards in each column, in the order drawn */
  lanes: { head: string | null; cells: { column: string; cards: BoardDrawnCard[] }[] }[];
  /** the proposed line, each with whether its *Approve* is drawn */
  proposed: { id: string; number: string | null; line: string; words: string; approve: boolean }[];
  /** the card held as hovered, and every card that is lit for it */
  hovered: string | null;
  lit: string[];
  /** how many cards can be dragged: none (the Board is read only) */
  draggable: number;
  /** what the Board says when there is nothing to put on it */
  empty: string | null;
}

/** One part of the Overview as the page drew it, read back from the page for the extension's test suite: its count, the rows with their words as drawn, and what it says when empty. */
export interface OverviewDrawnPart {
  /** how many there are in all, as the part's head says; null where the part has none */
  count: number | null;
  rows: { id: string | null; text: string }[];
  /** the line of an empty part; null when it has rows */
  empty: string | null;
  /** the part's box as laid out, in px: the whole box's height; the rows' scroll area, its content and how far it is scrolled; the first row's height. null where the part is not drawn */
  box: { height: number; body: number; content: number; scrolled: number; row: number } | null;
  /** the words of the card the box's `?` opened, as drawn; null while no card is open on this box */
  about: string | null;
  /** the box has a `?` in its head, and its label */
  help: string | null;
}

/** A leaf of the Order as the page drew it: where it stands, in its words. */
export interface OrderDrawnLeaf {
  id: string;
  number: string | null;
  /** the node, or the title, as drawn */
  line: string;
  column: number;
  /** `3 wait for it`; null when none */
  waited: string | null;
  chain: boolean;
  /** drawn ringed: the end of the arrow that was clicked */
  ringed: boolean;
  /** in the chain of the picked leaf or arrow (TK34c), drawn strong and above the rest */
  picked: boolean;
  /** drawn dim: something is picked and this is not in its chain */
  dim: boolean;
  /** the card's own paint is opaque: nothing under it shows through */
  opaque: boolean;
  /** the card's `z-index` as set: the layer it is drawn in */
  z: number;
  /** what it also waits for outside what is in view, as drawn */
  outside: string[];
}

/** A lane of the Order as the page drew it: open, with its cards, or folded, with its band and summary. */
export interface OrderDrawnLane {
  id: string;
  number: string | null;
  line: string;
  due: string | null;
  commits: string[];
  /** 0 for a lane under the focus; 1 for its parts */
  depth: number;
  open: boolean;
  /** a folded lane's summary under its name, as drawn; null when open */
  summary: string | null;
  /** a folded lane's band: the count drawn in each column, `column:count` */
  band: string[];
  /** a folded lane's band is drawn in front: a leaf of it is on the picked chain */
  lit: boolean;
  /** the lane's name is drawn dim: something is picked and no leaf of it is on its chain */
  dim: boolean;
  leaves: OrderDrawnLeaf[];
}

/** An arrow of the Order as the page drew it. */
export interface OrderDrawnArrow {
  from: string;
  to: string;
  /** an end is a folded lane's band */
  fromBand: boolean;
  toBand: boolean;
  /** the needs it stands for, and its words (`5 needs`) as drawn; null when it is one need between two cards */
  count: number;
  countWords: string | null;
  chain: boolean;
  byHand: boolean;
  between: boolean;
  met: boolean;
  /** drawn dashed */
  dashed: boolean;
  /** drawn stronger: on the longest chain, or in the chain of what was picked */
  strong: boolean;
  /** in the chain of the picked leaf or arrow (TK34c): drawn strong, in the layer above the cards */
  picked: boolean;
  /** drawn dim: something is picked and this is not in its chain */
  dim: boolean;
  /** the layer it is drawn in: under the cards, or (the picked chain's) over the dim ones */
  layer: "under" | "over";
}

/** The Order as the page drew it. */
export interface OrderDrawn {
  /** the head's words: `the longest chain: 4 leaves` */
  chain: string;
  size: string;
  /** the columns' words, in order */
  columns: string[];
  lanes: OrderDrawnLane[];
  arrows: OrderDrawnArrow[];
  /** the arrow that was clicked: the words the page says of it; null when none */
  picked: string | null;
  /** the layers as the page stacks them (`z-index` of each): the arrows under the cards, the picked chain's arrows over the dim cards and under its own cards. null for a layer that is not drawn */
  layers: { arrows: number; cards: number; pickedArrows: number | null; pickedCards: number | null };
  /** the leaf or arrow the page asked the chain of, and what it holds: the leaves and arrows in it; null when nothing is picked */
  chained: { leaf: string | null; arrow: { from: string; to: string } | null; leaves: number; arrows: number } | null;
  /** what it says in place of lanes */
  empty: string | null;
}

/** One row of the Backlog as the page drew it. */
export interface BacklogDrawnRow {
  id: string;
  rank: number | null;
  number: string | null;
  line: string;
  words: string;
  about: string[];
  /** `Plan it ▶` is drawn */
  planIt: boolean;
  why: string | null;
  draggable: boolean;
  selected: boolean;
}

/** One section of the Backlog as the page drew it. */
export interface BacklogDrawnSection {
  key: string;
  title: string;
  note: string | null;
  count: number;
  folded: boolean;
  /** the line is drawn over this section */
  lineAbove: boolean;
  rows: BacklogDrawnRow[];
}

/** The Backlog as the page drew it. */
export interface BacklogDrawn {
  counts: string;
  /** one entry for each list: the top task it is of (null: none), whether *+ Add an idea…* is drawn, and its sections in the order they stand */
  lists: { owner: string | null; add: boolean; sections: BacklogDrawnSection[] }[];
  /** the last line copied by *Plan it ▶*; null before one */
  copied: string | null;
  empty: string | null;
}

/** The Overview as the page drew it. */
export interface OverviewDrawn {
  /** the name the page's head line shows: the project's, or the focus's */
  title: string;
  /** how many places draw it: one, the head line's (the Overview's own head draws none) */
  titles: number;
  /** the Overview's own scroll box: how high it is and how high what is in it is. The page does not scroll when the two are equal */
  scroll: { height: number; content: number };
  size: string;
  counts: string;
  /** the parts, in the order they stand in the page: by name */
  parts: string[];
  /** the page draws the parts in one column (narrow) or two */
  columns: 1 | 2;
  yourTurn: OverviewDrawnPart;
  due: OverviewDrawnPart;
  work: OverviewDrawnPart;
  /** the drafts' one line, as drawn */
  drafts: string | null;
  nextUp: OverviewDrawnPart;
  stuck: OverviewDrawnPart;
  busy: OverviewDrawnPart;
  lately: OverviewDrawnPart;
  documents: OverviewDrawnPart;
  /** the part whose card is open (the page lets one card be open at a time); null when none is */
  helpOpen: string | null;
  /** the hints a box's head draws beside its name (words of the page's own, which no head has any more) */
  hints: string[];
}
