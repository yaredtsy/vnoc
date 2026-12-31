import assert from "node:assert/strict";
import { test } from "node:test";

import { INTRO_PAUSE_MS, CARD_AFTER_MS, CARD_MS, EDGE_MS, GLIDE_MS, MAX_CARDS_MOVING, SLIDE_PX, SPREAD_MS, STEP_MS, type Row, cardAt, lineAt, initialWatch, introWanted, planGrowth, stillBound, watchOpen } from "./growth.ts";

/** a column: `a` at the top, then `b`, `c` below it, each 96 px apart */
const rows = (...ids: string[]): Row[] => ids.map((id, i) => ({ id, x: id === "a" ? 0 : 340, y: i * 96, parentId: id === "a" ? null : "a" }));
const seen = (rs: Row[]) => rs.map(({ id, x, y }) => ({ id, x, y }));
const none: ReadonlySet<string> = new Set<string>();

test("opening a card: the cards below glide first, the new card's line starts when they have arrived", () => {
  const before = [{ id: "a", x: 0, y: 0 }, { id: "z", x: 0, y: 96 }];
  const after: Row[] = [{ id: "a", x: 0, y: 0, parentId: null }, { id: "n", x: 340, y: 96, parentId: "a" }, { id: "z", x: 0, y: 192, parentId: null }];
  const plan = planGrowth({ seen: before, rows: after, opened: new Set(["a"]), closed: false, reduced: false });
  assert.ok(plan);
  assert.deepEqual([...plan.glide.keys()], ["z"]);
  assert.deepEqual(plan.glide.get("z"), { from: { id: "z", x: 0, y: 96 }, to: { id: "z", x: 0, y: 192 } });
  assert.deepEqual([...plan.enter.keys()], ["n"]);
  assert.equal(plan.enter.get("n")!.at, GLIDE_MS);
  assert.equal(plan.total, GLIDE_MS + CARD_AFTER_MS + CARD_MS);
});

test("opening a card with nothing below it: the line starts at once", () => {
  const plan = planGrowth({ seen: [{ id: "a", x: 0, y: 0 }], rows: rows("a", "b"), opened: new Set(["a"]), closed: false, reduced: false });
  assert.equal(plan?.glide.size, 0);
  assert.equal(plan?.enter.get("b")?.at, 0);
});

test("several new cards start one after another, top to bottom, and the last starts at most 350 ms after the first", () => {
  const few = planGrowth({ seen: [{ id: "a", x: 0, y: 0 }], rows: rows("a", "b", "c", "d"), opened: new Set(["a"]), closed: false, reduced: false })!;
  assert.deepEqual([...few.enter.values()].map((e) => e.at), [0, STEP_MS, 2 * STEP_MS]);
  const ids = Array.from({ length: 40 }, (_, i) => `n${i}`);
  const many = planGrowth({ seen: [{ id: "a", x: 0, y: 0 }], rows: rows("a", ...ids), opened: new Set(["a"]), closed: false, reduced: false })!;
  const at = [...many.enter.values()].map((e) => e.at);
  assert.equal(at[0], 0);
  assert.ok(at.every((t, i) => i === 0 || t >= at[i - 1]), "top to bottom");
  assert.ok(Math.abs(at[at.length - 1] - SPREAD_MS) < 1e-9);
  assert.equal(many.total, SPREAD_MS + Math.max(EDGE_MS, CARD_AFTER_MS + CARD_MS));
});

test("a new card under a new card (a remembered subtree) enters too, after its parent", () => {
  const rs: Row[] = [{ id: "a", x: 0, y: 0, parentId: null }, { id: "b", x: 340, y: 0, parentId: "a" }, { id: "c", x: 680, y: 0, parentId: "b" }];
  const plan = planGrowth({ seen: [{ id: "a", x: 0, y: 0 }], rows: rs, opened: new Set(["a"]), closed: false, reduced: false })!;
  assert.ok(plan.enter.get("b")!.at < plan.enter.get("c")!.at);
});

test("closing: the cards below glide back, the closed ones just go (nothing enters)", () => {
  const before = [{ id: "a", x: 0, y: 0 }, { id: "n", x: 340, y: 96 }, { id: "z", x: 0, y: 192 }];
  const after: Row[] = [{ id: "a", x: 0, y: 0, parentId: null }, { id: "z", x: 0, y: 96, parentId: null }];
  const plan = planGrowth({ seen: before, rows: after, opened: none, closed: true, reduced: false })!;
  assert.deepEqual([...plan.glide.keys()], ["z"]);
  assert.equal(plan.enter.size, 0);
  assert.equal(plan.total, GLIDE_MS);
});

test("a refresh with the same cards, or one that brings new ones nobody opened, moves nothing", () => {
  const r = rows("a", "b");
  assert.equal(planGrowth({ seen: seen(r), rows: r, opened: none, closed: false, reduced: false }), null);
  assert.equal(planGrowth({ seen: [{ id: "a", x: 0, y: 0 }], rows: r, opened: none, closed: false, reduced: false }), null);
});

test("an opened card whose children have not come (its calls are being read) moves nothing, and the children are still its own when they come", () => {
  const first = watchOpen({ open: none, waiting: none }, new Set(["a"]), rows("a"));
  assert.deepEqual([...first.opened], ["a"]);
  assert.deepEqual([...first.watch.waiting], ["a"]);
  assert.equal(planGrowth({ seen: seen(rows("a")), rows: rows("a"), opened: first.opened, closed: first.closed, reduced: false }), null);
  const later = watchOpen(first.watch, new Set(["a"]), rows("a", "b"));
  assert.deepEqual([...later.opened], ["a"]);
  assert.equal(later.watch.waiting.size, 0);
  assert.ok(planGrowth({ seen: seen(rows("a")), rows: rows("a", "b"), opened: later.opened, closed: later.closed, reduced: false }));
  // and a refresh after that is nobody's opening
  const refresh = watchOpen(later.watch, new Set(["a"]), rows("a", "b", "c"));
  assert.equal(refresh.opened.size, 0);
});

test("closing a card that was still waiting forgets it", () => {
  const first = watchOpen({ open: none, waiting: none }, new Set(["a"]), rows("a"));
  const closed = watchOpen(first.watch, none, rows("a"));
  assert.equal(closed.closed, true);
  assert.equal(closed.watch.waiting.size, 0);
  assert.equal(closed.opened.size, 0);
});

test("a change of context or Focus starts a canvas with nothing open: its first layout is a drawing, not an opening", () => {
  const all = watchOpen({ open: new Set(["a"]), waiting: none }, new Set(["a"]), rows("a", "b"));
  assert.equal(all.opened.size, 0);
  assert.equal(all.closed, false);
  assert.equal(planGrowth({ seen: [], rows: rows("a", "b"), opened: all.opened, closed: all.closed, reduced: false }), null);
});

test("reduced motion, and more than 150 cards: no motion", () => {
  const args = { seen: [{ id: "a", x: 0, y: 0 }], opened: new Set(["a"]), closed: false };
  assert.equal(planGrowth({ ...args, rows: rows("a", "b"), reduced: true }), null);
  const big = rows("a", ...Array.from({ length: MAX_CARDS_MOVING }, (_, i) => `n${i}`));
  assert.equal(big.length, MAX_CARDS_MOVING + 1);
  assert.equal(planGrowth({ ...args, rows: big, reduced: false }), null);
  assert.ok(planGrowth({ ...args, rows: big.slice(0, MAX_CARDS_MOVING), reduced: false }));
});

test("a card being dragged never glides", () => {
  const before = [{ id: "a", x: 0, y: 0 }, { id: "z", x: 50, y: 50 }];
  const after: Row[] = [{ id: "a", x: 0, y: 0, parentId: null }, { id: "n", x: 340, y: 96, parentId: "a" }, { id: "z", x: 0, y: 192, parentId: null }];
  const plan = planGrowth({ seen: before, rows: after, opened: new Set(["a"]), closed: false, held: new Set(["z"]), reduced: false })!;
  assert.equal(plan.glide.size, 0);
});

test("a second opening starts from where the cards are drawn now", () => {
  const mid = [{ id: "a", x: 0, y: 0 }, { id: "z", x: 0, y: 140 }]; // z, half way to its row
  const after: Row[] = [{ id: "a", x: 0, y: 0, parentId: null }, { id: "n", x: 340, y: 96, parentId: "a" }, { id: "z", x: 0, y: 192, parentId: null }];
  assert.equal(planGrowth({ seen: mid, rows: after, opened: new Set(["a"]), closed: false, reduced: false })!.glide.get("z")!.from.y, 140);
});

test("the drawing: a glide lands on its row, a line draws from 0 to 1, a card comes in as the line arrives", () => {
  const plan = planGrowth({ seen: [{ id: "a", x: 0, y: 0 }, { id: "z", x: 0, y: 96 }], rows: [{ id: "a", x: 0, y: 0, parentId: null }, { id: "n", x: 340, y: 96, parentId: "a" }, { id: "z", x: 0, y: 192, parentId: null }], opened: new Set(["a"]), closed: false, reduced: false })!;
  assert.equal(cardAt(plan, "z", 0)!.y, 96);
  assert.equal(cardAt(plan, "z", GLIDE_MS)!.y, 192);
  assert.ok(cardAt(plan, "z", 60)!.y > 96 && cardAt(plan, "z", 60)!.y < 192);
  assert.equal(cardAt(plan, "a", 0), null);
  // frame 0 of the plan: the new card is not there, its line is not drawn
  assert.deepEqual(cardAt(plan, "n", 0), { x: 340 - SLIDE_PX, y: 96, opacity: 0 });
  assert.equal(lineAt(plan, "n", 0), 0);
  assert.equal(lineAt(plan, "n", GLIDE_MS + EDGE_MS), 1);
  // the card never shows before its line has started, and is whole once the line has arrived and it has had its time
  const at = plan.enter.get("n")!.at;
  for (let ms = 0; ms <= plan.total; ms += 8) if (cardAt(plan, "n", ms)!.opacity > 0) assert.ok(lineAt(plan, "n", ms) > 0.5, `card at ${ms} ms with a line at ${lineAt(plan, "n", ms)}`);
  assert.deepEqual(cardAt(plan, "n", plan.total), { x: 340, y: 96, opacity: 1 });
  assert.equal(lineAt(plan, "z", 10), 1); // a line the plan does not draw is whole
  assert.ok(at + CARD_AFTER_MS + CARD_MS <= plan.total);
});

test("a layout that comes meanwhile for another reason leaves a running plan alone, unless it moved the cards the plan is taking", () => {
  const plan = planGrowth({ seen: [{ id: "a", x: 0, y: 0 }], rows: rows("a", "b"), opened: new Set(["a"]), closed: false, reduced: false })!;
  assert.equal(stillBound(plan, rows("a", "b")), true);
  assert.equal(stillBound(plan, rows("a", "x", "b")), false);
  assert.equal(stillBound(plan, rows("a")), false);
});

test("a second opening: a card and a line still coming in from the first go on from the opacity and the drawn part they have", () => {
  // the first plan, half way: `b` is half opaque with a third of its line drawn; `z` is below and glides
  const first = planGrowth({ seen: [{ id: "a", x: 0, y: 0 }], rows: rows("a", "b"), opened: new Set(["a"]), closed: false, reduced: false })!;
  const ms = first.enter.get("b")!.at + CARD_AFTER_MS + CARD_MS / 2;
  const here = cardAt(first, "b", ms)!;
  assert.ok(here.opacity > 0.2 && here.opacity < 0.95);
  const drawn = lineAt(first, "b", ms);
  const seenNow = [{ id: "a", x: 0, y: 0 }, { id: "b", x: here.x, y: here.y, opacity: here.opacity, line: drawn }];
  const after: Row[] = [{ id: "a", x: 0, y: 0, parentId: null }, { id: "b", x: 340, y: 0, parentId: "a" }, { id: "n", x: 340, y: 96, parentId: "a" }];
  const second = planGrowth({ seen: seenNow, rows: after, opened: new Set(["a"]), closed: false, reduced: false })!;
  assert.deepEqual([...second.carry.keys()], ["b"]);
  assert.deepEqual([...second.enter.keys()], ["n"]);
  // at its start the second plan draws b exactly as the first left it, and then goes on to 1
  assert.ok(Math.abs(cardAt(second, "b", 0)!.opacity - here.opacity) < 1e-9);
  assert.ok(Math.abs(lineAt(second, "b", 0) - drawn) < 1e-9);
  assert.equal(cardAt(second, "b", second.carry.get("b")!.ms)!.opacity, 1);
  assert.equal(lineAt(second, "b", second.carry.get("b")!.ms), 1);
  let last = 0;
  for (let t = 0; t <= second.total; t += 5) {
    const o = cardAt(second, "b", t)!.opacity;
    assert.ok(o >= last - 1e-9, "never goes back");
    last = o;
  }
  assert.ok(second.total >= second.carry.get("b")!.ms);
  assert.equal(stillBound(second, after), true);
});

test("a card that is whole is not carried", () => {
  const after: Row[] = [{ id: "a", x: 0, y: 0, parentId: null }, { id: "b", x: 340, y: 0, parentId: "a" }, { id: "n", x: 340, y: 96, parentId: "a" }];
  const plan = planGrowth({ seen: [{ id: "a", x: 0, y: 0 }, { id: "b", x: 340, y: 0 }], rows: after, opened: new Set(["a"]), closed: false, reduced: false })!;
  assert.equal(plan.carry.size, 0);
});

// CM2: Focus (or Explore) on a function connects its calls
const root: Row = { id: "f", x: 0, y: 0, parentId: null };
const calls = (n: number, under = "f"): Row[] => Array.from({ length: n }, (_, i) => ({ id: `${under}/c${i}`, x: 340, y: (i + 1) * 96, parentId: under }));
const focus = (all: Row[], extra = {}) => planGrowth({ seen: [{ id: "f", x: 0, y: 0 }], rows: all, opened: new Set(["f"]), closed: false, reduced: false, pause: INTRO_PAUSE_MS, ...extra });

test("which drawings are an opening: a function or a class in Focus, the first time, not the page's first drawing", () => {
  const base = { kind: "function", role: "node", seenBefore: false, pageHasDrawn: true };
  assert.equal(introWanted(base), true);
  assert.equal(introWanted({ ...base, kind: "class" }), true);
  assert.equal(introWanted({ ...base, seenBefore: true }), false); // back to a context drawn before; a refresh or reload that makes the canvas anew
  assert.equal(introWanted({ ...base, pageHasDrawn: false }), false); // a restored window, a reload
  for (const kind of ["folder", "file"]) assert.equal(introWanted({ ...base, kind }), false);
  assert.equal(introWanted({ ...base, role: "call" }), false);
});

test("Focus, calls known already: the card is there, nothing glides, and the calls connect after a pause of at most 120 ms", () => {
  const plan = focus([root, ...calls(3)])!;
  assert.equal(plan.glide.size, 0);
  assert.equal(plan.enter.has("f"), false);
  assert.equal(cardAt(plan, "f", 0), null);
  const starts = [...plan.enter.values()].map((e) => e.at);
  assert.equal(starts[0], INTRO_PAUSE_MS);
  assert.ok(INTRO_PAUSE_MS <= 120);
  assert.deepEqual(starts, [100, 135, 170]);
  // in the first frame no call is there and no line is drawn
  for (const id of plan.enter.keys()) {
    assert.equal(cardAt(plan, id, 0)!.opacity, 0);
    assert.equal(lineAt(plan, id, 0), 0);
  }
});

test("Focus, calls that come later: the card alone (with its spinner), and they connect when they arrive, with no pause", () => {
  const first = initialWatch(none, "f", true, [root]);
  assert.deepEqual([...first.waiting], ["f"]);
  assert.equal(focus([root], { pause: INTRO_PAUSE_MS }), null);
  const arrived = watchOpen(first, first.open, [root, ...calls(3)]);
  assert.deepEqual([...arrived.opened], ["f"]);
  const plan = planGrowth({ seen: [{ id: "f", x: 0, y: 0 }], rows: [root, ...calls(3)], opened: arrived.opened, closed: false, reduced: false })!;
  assert.equal(plan.glide.size, 0);
  assert.equal([...plan.enter.values()][0].at, 0);
  assert.equal(arrived.watch.waiting.size, 0);
});

test("Focus on a function whose calls turn out to be none stops waiting, so a later refresh that adds one is nobody's opening", () => {
  const first = initialWatch(none, "f", true, [root]);
  const answered = watchOpen(first, first.open, [root], new Set(["f"]));
  assert.equal(answered.watch.waiting.size, 0);
  const later = watchOpen(answered.watch, answered.watch.open, [root, ...calls(1)]);
  assert.equal(later.opened.size, 0);
});

test("a drawing that is not an opening waits for nothing", () => {
  assert.equal(initialWatch(none, "f", false, [root]).waiting.size, 0);
  assert.equal(initialWatch(none, "f", true, [root, ...calls(2)]).waiting.size, 0);
});

test("more than one level at once: only the first level connects; the levels below fade in with their parent's card; the last starts at most 350 ms after the first", () => {
  const first = calls(40);
  const all = [root, ...first.flatMap((c) => [c, ...calls(2, c.id).map((d) => ({ ...d, id: `${c.id}${d.id}`, parentId: c.id }))])];
  const plan = focus(all, { pause: 0 })!;
  const entries = [...plan.enter.entries()];
  const line1 = entries.filter(([id]) => first.some((c) => c.id === id));
  const deeper = entries.filter(([id]) => !first.some((c) => c.id === id));
  assert.equal(deeper.length, 80);
  for (const [, e] of deeper) {
    assert.equal(e.at, e.card); // its line and itself start together...
    assert.equal(e.lineMs, e.cardMs); // ...and take as long as its parent's card does
  }
  const parentOf = new Map(all.map((r) => [r.id, r.parentId]));
  for (const [id, e] of deeper) assert.equal(e.card, plan.enter.get(parentOf.get(id)!)!.card);
  const starts = entries.flatMap(([, e]) => [e.at, e.card]);
  assert.ok(Math.max(...starts) - Math.min(...line1.map(([, e]) => e.at)) <= SPREAD_MS + 1e-9, "the last one starts within 350 ms of the first");
});

test("Focus with reduced motion, or with more than 150 cards: nothing moves", () => {
  assert.equal(focus([root, ...calls(3)], { reduced: true }), null);
  assert.equal(focus([root, ...calls(MAX_CARDS_MOVING)]), null);
  assert.ok(focus([root, ...calls(MAX_CARDS_MOVING - 1)]));
});
