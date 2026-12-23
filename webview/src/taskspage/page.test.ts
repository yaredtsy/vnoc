import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { TaskListRow, TasksList } from "@vnoc/shared/tasks.ts";
import { COLUMNS, arrowOf, fitHidden, nextSort, shownColumns, templateOf } from "./columns.ts";
import { dueLook } from "./due.ts";
import { foldRows, isTree, itemsOf, pageKey, rowsOf } from "./items.ts";
import { crumbWords, drawnOf, headChildren } from "./report.ts";
import { chainOf, LAYER } from "./order/chain.ts";
import { DEFAULT_STATE, askBoardOf, askOf, askOrderOf, askOverviewOf, foldsKey, readKept } from "./state.ts";
import { ROW_H, scrollTo, windowOf } from "./window.ts";

// What the Tasks page decides on its own: what it keeps, what it asks, which rows are on screen, where a key goes. Every word and number in the rows is the core's: the goldens of the core are the fixtures.

const golden = (name: string): TasksList => JSON.parse(readFileSync(new URL(`../../../crates/vnoc/tests/golden/${name}`, import.meta.url), "utf8"));
const all = golden("task-list-view.json");
const grouped = golden("task-list-grouped.json");
const rows = (list: TasksList): TaskListRow[] => list.groups.flatMap((g) => g.rows);

test("a kept state is read defensively: what is wrong in it is the default, and an unknown column is not hidden", () => {
  assert.deepEqual(readKept(null), DEFAULT_STATE);
  assert.deepEqual(readKept("nonsense"), DEFAULT_STATE);
  assert.deepEqual(readKept({ focus: "k1a0", group: "file", show: "leaves", sort: { by: "due", desc: true }, hidden: ["size", "number", 3], open: ["a", 1, "b"] }), { view: "overview", focus: "k1a0", group: "file", show: "leaves", sort: { by: "due", desc: true }, hidden: ["size"], open: ["a", "b"], code: "all", order: {}, board: "cards", panel: null });
  assert.deepEqual(readKept({ focus: "", group: 7, show: "weird", sort: { by: 1 } }), DEFAULT_STATE);
});

test("the panel's width is kept as a number of px and read back as one, and anything else is none", () => {
  assert.equal(DEFAULT_STATE.panel, null);
  assert.equal(readKept({ panel: 512 }).panel, 512);
  assert.equal(readKept({ panel: "512" }).panel, null);
  assert.equal(readKept({ panel: 3 }).panel, null, "under the least a panel has");
});

test("the first view is the Overview, and the List is kept when it was the one on screen; a view nobody knows is the Overview", () => {
  assert.equal(DEFAULT_STATE.view, "overview");
  assert.equal(readKept({ view: "list" }).view, "list");
  assert.equal(readKept({ view: "board" }).view, "board");
  assert.equal(readKept({ view: "timeline" }).view, "overview");
  assert.equal(readKept({ focus: "k1a0" }).view, "overview", "what was kept before there were two views");
});

test("the Overview asks the core for where it is, and nothing of the List's", () => {
  assert.deepEqual(askOverviewOf(DEFAULT_STATE), {});
  assert.deepEqual(askOverviewOf({ ...DEFAULT_STATE, focus: "k1a0", group: "file", sort: { by: "due", desc: true } }), { focus: "k1a0" });
});

test("1 to 5 are the views, in the order of the bar", () => {
  assert.deepEqual(pageKey("1", [], -1, null, new Set(), true), { type: "view", view: "overview" });
  assert.deepEqual(pageKey("2", [], -1, null, new Set(), true), { type: "view", view: "list" });
  assert.deepEqual(pageKey("3", [], -1, null, new Set(), true), { type: "view", view: "board" });
  assert.deepEqual(pageKey("4", [], -1, null, new Set(), true), { type: "view", view: "order" });
  assert.deepEqual(pageKey("5", [], -1, null, new Set(), true), { type: "view", view: "backlog" });
  assert.equal(pageKey("6", [], -1, null, new Set(), true), null, "Timeline, Insights and Agents are not built");
  assert.equal(pageKey("7", [], -1, null, new Set(), true), null, "a view that is not built has no key");
});

test("the ask has what was kept and the search, and leaves out what is not set", () => {
  assert.deepEqual(askOf(DEFAULT_STATE, ""), { group: "plan", show: "all" });
  assert.deepEqual(askOf({ ...DEFAULT_STATE, focus: "k1a0", group: "file", sort: { by: "changed", desc: true } }, "  like "), { group: "file", show: "all", focus: "k1a0", search: "like", sort: { by: "changed", desc: true } });
});

test("a head sorts ascending, then descending, then not at all; another head starts again", () => {
  const a = nextSort(null, "due");
  assert.deepEqual(a, { by: "due", desc: false });
  const b = nextSort(a, "due");
  assert.deepEqual(b, { by: "due", desc: true });
  assert.equal(nextSort(b, "due"), null);
  assert.deepEqual(nextSort(b, "size"), { by: "size", desc: false });
  assert.deepEqual([arrowOf(a, "due"), arrowOf(b, "due"), arrowOf(b, "size"), arrowOf(null, "due")], ["▲", "▼", "", ""]);
});

test("a hidden column is not in the grid, and the three that name a row cannot be hidden", () => {
  assert.equal(shownColumns([]).length, COLUMNS.length);
  assert.deepEqual(shownColumns(["who", "size", "number"]).map((c) => c.key), ["number", "task", "state", "due", "kind", "changed"]);
  assert.deepEqual(shownColumns(["who", "size", "due", "kind", "changed"]).map((c) => c.key), ["number", "task", "state"], "number, task and state stay");
  assert.equal(templateOf(["who", "size", "due", "kind", "changed"]), "56px minmax(180px, 1fr) 104px");
});

test("a page with no room for every column gives up the last ones first, one at a time, and keeps number, task and state", () => {
  assert.deepEqual(fitHidden([], null), [], "no width measured yet: nothing is given up");
  assert.deepEqual(fitHidden([], 2000), []);
  assert.deepEqual(fitHidden([], 820), ["changed"]);
  assert.deepEqual(fitHidden([], 640), ["changed", "kind", "due"]);
  assert.deepEqual(fitHidden([], 100), ["changed", "kind", "due", "size", "who"], "what names a row stays");
  assert.deepEqual(fitHidden(["size"], 780), ["size"], "a column the person hid counts for room: nothing more is given up");
  assert.deepEqual(fitHidden(["size"], 700), ["size", "changed"]);
});

test("a task's rows are folded at first and a parent opens what is under it, one level at a time", () => {
  const tree = rows(all);
  const first = foldRows(tree, new Set());
  assert.deepEqual(first.map((r) => r.number), ["1", "2", "3"], "the three tasks, and nothing under them");
  const likes = tree.find((r) => r.number === "1")!;
  const one = foldRows(tree, new Set([likes.id]));
  assert.ok(one.some((r) => r.number === "1.1") && !one.some((r) => r.number === "1.1.2"), "its parts, and not their leaves");
  const part = tree.find((r) => r.number === "1.1")!;
  const two = foldRows(tree, new Set([likes.id, part.id]));
  assert.ok(two.some((r) => r.number === "1.1.2"));
  // an id that is not a parent does nothing
  assert.equal(foldRows(tree, new Set(["zzzz"])).length, 3);
});

test("at the plan every level is a tree, folded; a search shows what the core kept, whole", () => {
  assert.equal(isTree(all), true);
  assert.equal(itemsOf(all, new Set(), false).length, 3);
  assert.equal(itemsOf(all, new Set(), true).length, rows(all).length, "searching: every row the core gave");
  assert.equal(isTree(grouped), false);
});

test("a grouping is a head for each group and its rows, flat, in the core's order", () => {
  const items = itemsOf(grouped, new Set(), false);
  const heads = items.filter((i) => i.kind === "head");
  assert.deepEqual(heads.map((h) => (h.kind === "head" ? h.title : "")), grouped.groups.map((g) => g.title));
  assert.equal(items.length, grouped.groups.length + rows(grouped).length);
  assert.equal(items[0].kind, "head");
  assert.equal(rowsOf(items).length, rows(grouped).length);
});

test("the keys move over the rows on screen, fold and unfold a tree, select, focus and go up", () => {
  const shown = foldRows(rows(all), new Set());
  const open = new Set<string>();
  assert.deepEqual(pageKey("ArrowDown", shown, -1, null, open, true), { type: "focusRow", id: shown[0].id });
  assert.deepEqual(pageKey("ArrowDown", shown, shown.length - 1, null, open, true), { type: "focusRow", id: shown[shown.length - 1].id }, "never past the last");
  assert.deepEqual(pageKey("ArrowUp", shown, 0, null, open, true), { type: "focusRow", id: shown[0].id });
  assert.deepEqual(pageKey("End", shown, 0, null, open, true), { type: "focusRow", id: shown[shown.length - 1].id });
  assert.deepEqual(pageKey("ArrowRight", shown, 0, null, open, true), { type: "open", id: shown[0].id });
  assert.deepEqual(pageKey("ArrowLeft", shown, 0, null, new Set([shown[0].id]), true), { type: "shut", id: shown[0].id });
  assert.equal(pageKey("ArrowRight", shown, 0, null, open, false), null, "a flat list has nothing to unfold");
  // Enter selects; Enter on the row that is selected focuses there when it is a parent
  assert.deepEqual(pageKey("Enter", shown, 0, null, open, true), { type: "select", id: shown[0].id });
  assert.deepEqual(pageKey("Enter", shown, 0, shown[0].id, open, true), { type: "zoom", id: shown[0].id });
  const leaf = rows(all).find((r) => !r.has_children)!;
  assert.deepEqual(pageKey("Enter", [leaf], 0, leaf.id, open, true), { type: "select", id: leaf.id }, "a leaf has nothing to focus");
  assert.deepEqual(["Backspace", "/", "y", "Y", "?", "Escape"].map((k) => pageKey(k, shown, 0, null, open, true)?.type), ["up", "search", "turn", "turn", "legend", "escape"]);
  assert.equal(pageKey("q", shown, 0, null, open, true), null);
  assert.equal(pageKey("ArrowDown", [], -1, null, open, true), null, "no rows, no move");
  // left on a folded child goes to its parent, when the parent is on screen
  const opened = foldRows(rows(all), new Set([shown[0].id]));
  assert.deepEqual(pageKey("ArrowLeft", opened, 1, null, new Set([shown[0].id]), true), { type: "focusRow", id: shown[0].id });
});

test("a plan of a thousand rows draws the rows on screen and a few beyond, and a key's row is brought into view with the least movement", () => {
  const { start, end } = windowOf(1000, 0, 480);
  assert.equal(start, 0);
  assert.ok(end >= 20 && end <= 40, `${end} rows drawn of 1000`);
  const middle = windowOf(1000, 12_000, 480);
  assert.ok(middle.start > 400 && middle.end - middle.start <= 40, JSON.stringify(middle));
  assert.deepEqual(windowOf(0, 0, 480), { start: 0, end: 0 });
  assert.deepEqual(windowOf(5, 0, 480), { start: 0, end: 5 }, "never more rows than there are");
  assert.equal(scrollTo(10, 0, 480), 0, "in view: where it is");
  assert.equal(scrollTo(50, 0, 480), 50 * ROW_H + ROW_H - 480, "below: its bottom at the area's bottom");
  assert.equal(scrollTo(2, 1000, 480), 2 * ROW_H, "above: its top");
});

test("a date is said as the core says it, whole, and coloured by its mark: late, due soon, or quiet", () => {
  const rowsWithDue = rows(all).filter((r) => r.due !== null);
  assert.ok(rowsWithDue.length > 0);
  const task = rowsWithDue.find((r) => r.due!.from === null)!;
  assert.deepEqual(dueLook(task.due!), { text: "20 Dec · late", tone: "late", title: "due 2026-12-20" });
  const below = rowsWithDue.find((r) => r.due!.from !== null)!;
  assert.equal(dueLook(below.due!).title, "due 2026-12-20, from Add likes");
  // the page joins nothing: the line is the core's `text`, as it came
  const said = { day: "2026-12-30", short: "30 Dec", mark: null, from: null, after: { task: "Add likes", day: "2026-12-20", short: "20 Dec" }, text: "30 Dec · after Add likes (20 Dec)", title: "due 2026-12-30" };
  assert.deepEqual(dueLook(said), { text: "30 Dec · after Add likes (20 Dec)", tone: "quiet", title: "due 2026-12-30" });
  assert.equal(dueLook({ ...said, mark: "due soon", text: "30 Dec · due soon" }).tone, "soon");
});

test("what the page tells the suite is the words it drew: crumbs, columns, groups and the rows on screen", () => {
  assert.deepEqual(crumbWords(grouped), [grouped.project, "1 Add likes"]);
  assert.deepEqual(crumbWords(all), [all.project], "at the top: the project's name alone, a title");
  const items = itemsOf(grouped, new Set(), false);
  const drawn = drawnOf({ kept: { ...DEFAULT_STATE, group: "file", show: "leaves", hidden: ["kind"] }, search: "", list: grouped, frame: grouped, overview: null, order: null, backlog: null, board: null, items, drawn: rowsOf(items).slice(0, 3), turnOpen: false, turnCount: 2, selected: null, panel: null, panelHead: null, panelWidth: null, panelViewer: null, panelBlocks: [], open: new Set(), narrow: false, legend: false });
  assert.deepEqual(drawn.columns, ["#", "Task", "State", "Who / waits for", "Size", "Due", "Changed"]);
  assert.equal(drawn.rowsDrawn, 3);
  assert.equal(drawn.rowsTotal, rows(grouped).length);
  assert.deepEqual(drawn.groups.map((g) => g.title), grouped.groups.map((g) => g.title));
  assert.equal(drawn.rows[0].line, rows(grouped)[0].node?.name ?? rows(grouped)[0].line, "a node is named by its name");
  assert.equal(drawn.turnCount, 2);
});

test("the head says which of its names carry the dim count of a parent outside its limit, as the core said it, and the rows carry theirs", () => {
  const wide = { count: 7, situation: "wide" as const, words: "7 children: the limit is 2–5" };
  const single = { count: 1, situation: "single" as const, words: "1 child: the limit is 2–5" };
  assert.deepEqual(headChildren(all), [], "a plan inside its limits says nothing");
  const top = { ...all, project_children: wide };
  assert.deepEqual(headChildren(top), [{ name: top.project, count: 7, words: "7 children: the limit is 2–5" }]);
  // focused: the project's name, and the crumbs that carry one (the project's own crumb is its name, not a second mark)
  const focused = { ...grouped, project_children: wide, crumbs: grouped.crumbs.map((c, i) => (i === grouped.crumbs.length - 1 ? { ...c, children: single } : c)) };
  const names = headChildren(focused).map((h) => h.name);
  assert.deepEqual(names, [grouped.project, grouped.crumbs.filter((c) => !c.project).at(-1)!.text]);
  const items = itemsOf(grouped, new Set(), false);
  const first = rowsOf(items)[0];
  const marked = drawnOf({ kept: { ...DEFAULT_STATE }, search: "", list: grouped, frame: focused, overview: null, order: null, backlog: null, board: null, items, drawn: [{ ...first, children: wide }], turnOpen: false, turnCount: null, selected: null, panel: null, panelHead: null, panelWidth: null, panelViewer: null, panelBlocks: [], open: new Set(), narrow: false, legend: false });
  assert.deepEqual(marked.rows[0].children, { count: 7, words: "7 children: the limit is 2–5" });
  assert.deepEqual(marked.headChildren.map((h) => h.count), [7, 1]);
});

test("the five views are what was kept, and one that is none of them is the Overview; every view is asked only where the page is", () => {
  for (const view of ["overview", "list", "board", "order", "backlog"] as const) assert.equal(readKept({ view }).view, view);
  assert.equal(readKept({ view: "grid" }).view, "overview");
  assert.deepEqual(askOverviewOf({ ...DEFAULT_STATE, focus: "k1a0", view: "order" }), { focus: "k1a0" });
  assert.deepEqual(askOverviewOf({ ...DEFAULT_STATE, view: "backlog" }), {});
});

test("the Board asks where the page is and whether a card is a task or a leaf; `cards · leaves` is kept, and a kept state that is wrong is cards", () => {
  assert.deepEqual(askBoardOf(DEFAULT_STATE), { show: "cards" });
  assert.deepEqual(askBoardOf({ ...DEFAULT_STATE, focus: "k1a0", board: "leaves" }), { focus: "k1a0", show: "leaves" });
  assert.equal(readKept({ board: "leaves" }).board, "leaves");
  assert.equal(readKept({ board: "grid" }).board, "cards");
  assert.equal(readKept({}).board, "cards");
  assert.equal(readKept(null).board, "cards");
});

test("the Order asks with the lanes the page opened or folded by hand, for each focus, and with nothing when it changed none; a kept state that is wrong has none", () => {
  assert.equal(foldsKey(null), "");
  assert.equal(foldsKey("k1a0"), "k1a0");
  const kept = { ...DEFAULT_STATE, order: { "": { all: null, open: ["k4a0"], folded: [] }, k4a0: { all: "fold" as const, open: ["k4b1"], folded: ["k4b2"] } } };
  assert.deepEqual(askOrderOf(kept, null, null), { open: ["k4a0"] });
  assert.deepEqual(askOrderOf({ ...kept, focus: "k4a0" }, null, null), { focus: "k4a0", all: "fold", open: ["k4b1"], folded: ["k4b2"] });
  assert.deepEqual(askOrderOf({ ...kept, focus: "k9" }, null, "c"), { focus: "k9", leaf: "c" }, "another focus has its own");
  assert.deepEqual(askOrderOf({ ...DEFAULT_STATE, order: { "": { all: "open", open: [], folded: [] } } }, null, null), { all: "open" });
  assert.deepEqual(readKept({ order: { "": { all: "open", open: ["a", 1], folded: "no" }, k1: 7, k2: { all: "sideways" } } }).order, { "": { all: "open", open: ["a"], folded: [] }, k2: { all: null, open: [], folded: [] } });
  assert.deepEqual(readKept({ order: "nonsense" }).order, {});
});

test("the Order asks for the chain of the leaf or the arrow that was picked, never both, and draws it only while it is the chain it asked for", () => {
  assert.deepEqual(askOrderOf({ ...DEFAULT_STATE, focus: "k1a0" }, null, null), { focus: "k1a0" });
  assert.deepEqual(askOrderOf(DEFAULT_STATE, null, "k2b1"), { leaf: "k2b1" });
  assert.deepEqual(askOrderOf(DEFAULT_STATE, { from: "a", to: "b" }, null), { arrow: { from: "a", to: "b" } });
  assert.deepEqual(askOrderOf(DEFAULT_STATE, { from: "a", to: "b" }, "c"), { leaf: "c" }, "a leaf wins: the page holds one pick");
  const selection = { of: { leaf: "c" }, leaves: ["c", "d"], arrows: [{ from: "c", to: "d" }], lanes: [] };
  assert.equal(chainOf({ selection }, null, "c"), selection);
  assert.equal(chainOf({ selection }, null, "d"), null, "the answer on the page is of another leaf");
  assert.equal(chainOf({ selection }, null, null), null, "nothing is picked now");
  const arrow = { of: { arrow: { from: "a", to: "b" } }, leaves: ["a", "b"], arrows: [{ from: "a", to: "b" }], lanes: [] };
  assert.equal(chainOf({ selection: arrow }, { from: "a", to: "b" }, null), arrow);
  assert.equal(chainOf({ selection: arrow }, { from: "b", to: "a" }, null), null);
  assert.equal(chainOf({}, null, "c"), null);
  // the layers, bottom to top: every arrow, the cards, the picked chain's arrows, its cards
  assert.ok(LAYER.arrows < LAYER.cards && LAYER.cards < LAYER.pickedArrows && LAYER.pickedArrows < LAYER.pickedCards);
});
