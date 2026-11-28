import assert from "node:assert/strict";
import { test } from "node:test";

import type { TreeNode } from "@vnoc/shared/messages";
import { type Intent, MAIN, type Session, emptySession, reduce, tourContextId } from "@vnoc/shared/session.ts";
import type { Place, TourRow, TourStop, TourView } from "@vnoc/shared/tours.ts";
import { QUIET_CHECK_MS, REREAD_MS, Tours, type ToursDeps, appearance, pickItem, readableIds, selectionKey, shouldCheckQuiet, shouldPoll, tourContext, vnocIsAbove, whatToAsk } from "./tours.ts";

// The decisions of the host's holder that need no VS Code: which notification asks again, when the 2-second re-read runs, what the selection is for a place.

const node = (id: string, kind: TreeNode["kind"], children: TreeNode[] = []): TreeNode => ({ id, kind, name: id, path: id, qualname: null, range: null, syntax_error: false, node_id: null, docs: 0, link: null, children });
const tree = node("/", "folder", [node("a.py", "file", [node("a.py::f", "function"), node("a.py::g", "function")]), node("b.py", "file")]);
const calls = () => undefined;

const stop = (id: string, key: string | null, steps: string[]): TourStop => ({
  number: Number(id.slice(1)), id, depth: 0, planned: key === null, kind: key === null ? null : "function", name: id, path: "a.py", qualname: id, key, steps: steps.length, blocks: [],
  reading: steps.map((step) => ({ id: step, kind: "intro" as const, depth: step.includes(".") ? 1 : 0, parent: null, title: null, text: "", lines: null })),
});
const place = (at: string, over: Partial<Place> = {}): Place => ({
  at, seen: [], back: [], moved: "", by: "reader", open: true,
  // what the core makes of `at` (the tests do not compute it: `s1.b1` is stop s1)
  stop: at === "cover" || at === "end" ? null : at.split(".")[0], position: null, unseen: 0, first_unseen: null, ...over,
});
const view = (at: string, over: Partial<TourView> = {}): TourView => ({
  id: "t-1", title: "T", detail: "normal", state: "finished", folder: "private", written: 3, planned: 0, steps: 5, minutes: 1, pinned: false, writing: null, quiet: false, of: 3, offers: null, problems: [],
  place: place(at),
  stops: [stop("s1", "a.py::f", ["s1", "s1.b1"]), stop("s2", "a.py::g", ["s2"]), stop("s3", null, ["s3"])],
  ...over,
});

test("a change to a tour asks again for what the window shows: the open tour when it is named, the list when one is held", () => {
  assert.deepEqual(whatToAsk(["t-1"], "t-1", false), { tour: true, list: false });
  assert.deepEqual(whatToAsk(["t-2"], "t-1", false), { tour: false, list: false }, "another tour, and no list held");
  assert.deepEqual(whatToAsk(["t-2"], "t-1", true), { tour: false, list: true }, "any tour may be a row of the list");
  assert.deepEqual(whatToAsk(["t-2", "t-1"], "t-1", true), { tour: true, list: true });
  assert.deepEqual(whatToAsk(["t-1"], null, false), { tour: false, list: false }, "no tour open");
  assert.deepEqual(whatToAsk([], "t-1", false), { tour: false, list: false });
});

test(".vnoc/ is above the opened folder when the git root is a folder above it; unknown, or the same folder, or elsewhere, is not", () => {
  assert.equal(vnocIsAbove("/work/repo/app", "/work/repo"), true);
  assert.equal(vnocIsAbove("/work/repo/app/deeper", "/work/repo"), true);
  assert.equal(vnocIsAbove("/work/repo", "/work/repo"), false, "the watcher sees .vnoc/ in the folder that was opened");
  assert.equal(vnocIsAbove("/work/repo", "/work/repo/"), false);
  assert.equal(vnocIsAbove("/work/other", "/work/repo"), false);
  assert.equal(vnocIsAbove("/work/repo", "/work/repo/app"), false, "a git root below the opened folder is below it");
  assert.equal(vnocIsAbove("/work/repo", undefined), false, "the core has not said where the git root is");
  assert.equal(vnocIsAbove(undefined, "/work/repo"), false, "no folder is open");
});

test("the re-read runs only while a tour is open and .vnoc/ is above the opened folder", () => {
  assert.equal(shouldPoll(true, true), true);
  assert.equal(shouldPoll(true, false), false);
  assert.equal(shouldPoll(false, true), false);
  assert.equal(shouldPoll(false, false), false);
});

test("the selection is the current stop's key, read from `place.stop`; at the cover or the end, the first stop's; none for a stop with no node", () => {
  assert.equal(selectionKey(view("cover")), "a.py::f");
  assert.equal(selectionKey(view("end")), "a.py::f");
  assert.equal(selectionKey(view("s1.b1")), "a.py::f");
  assert.equal(selectionKey(view("s2")), "a.py::g");
  assert.equal(selectionKey(view("s3")), null, "a planned stop has no node");
  assert.equal(selectionKey(view("s1", { place: place("s1", { stop: "s2" }) })), "a.py::g", "the core's word is the stop, not the step id");
  assert.equal(selectionKey(view("s9")), null, "a stop the view does not have selects nothing");
  assert.equal(selectionKey(view("cover", { stops: [] })), null, "a tour with no stop");
});

test("a row of Open Tour… says what the row says", () => {
  const row: TourRow = { id: "t-1", folder: "private", readable: true, title: "Retry charge", question: "Why does it retry?", quiet: false, root: null, place: null, offers: null, words: "stop 4 · 9 stops", state_word: "stop 4" };
  assert.deepEqual({ ...pickItem(row), row: undefined }, { label: "Retry charge", description: "stop 4 · 9 stops", detail: "Why does it retry?", row: undefined });
  const broken: TourRow = { id: "t-9", folder: "private", readable: false, problem: "line 1: not a tour", quiet: false, root: null, place: null, offers: null, words: "cannot be read", state_word: "" };
  assert.deepEqual({ ...pickItem(broken), row: undefined }, { label: "t-9", description: "cannot be read", detail: "line 1: not a tour", row: undefined });
  // a tour on the node the picker was opened for says why it is there (the core's `on.words`), then what the row says
  const onNode: TourRow = { ...row, on: { how: "stops", stops: [2, 4], inside: 0, first: "s2", of: 4, words: "stops 2 and 4 of 4" } };
  assert.equal(pickItem(onNode).description, "stops 2 and 4 of 4 · stop 4 · 9 stops");
});

// ── the holder, with a host that is only a record ─────────────────────────────────────────────────────────────────────────

/** A host: the core answers from `answers`, every request and event is kept, the session is a real one, and `every` is a clock the test turns. */
function makeHost(opts: { above: boolean; answer?: TourView; rows?: TourRow[]; counts?: Record<string, number>; canvasVisible?: boolean }) {
  let session: Session = emptySession();
  const requests: [string, unknown][] = [];
  const events: [string, unknown][] = [];
  const dispatched: [Intent, string][] = [];
  const timers: { ms: number; run: () => void; stopped: boolean }[] = [];
  let answer = opts.answer ?? view("cover");
  let rows = opts.rows ?? [];
  let counts: Record<string, number> = opts.counts ?? {};
  let canvasVisible = opts.canvasVisible ?? false;
  const opened: string[] = [];
  const status: (string | null)[] = [];
  const announced: string[] = [];
  /** how many more times the core refuses each method with "ask again" (`data.askAgain`), as it does while its first build is held */
  const refusals = new Map<string, number>();
  let slept = 0;
  const host: ToursDeps = {
    sleep: async () => void slept++,
    request: (async (method: string, params: unknown) => {
      requests.push([method, params]);
      const left = refusals.get(method) ?? 0;
      if (left > 0) {
        refusals.set(method, left - 1);
        throw Object.assign(new Error("the index is being read and is not ready yet: ask again"), { code: -32803, data: { askAgain: true } });
      }
      if (method === "vnoc/tour") return answer;
      if (method === "vnoc/tours") return { tours: rows };
      if (method === "vnoc/tourCounts") return { counts };
      return place("cover");
    }) as ToursDeps["request"],
    session: () => session,
    dispatch: (intent, context) => {
      dispatched.push([intent, context]);
      session = reduce(session, context, intent, tree, calls);
    },
    emit: ((name: string, data: unknown) => void events.push([name, data])) as ToursDeps["emit"],
    vnocAbove: () => opts.above,
    every: (ms, run) => {
      const timer = { ms, run, stopped: false };
      timers.push(timer);
      return { stop: () => void (timer.stopped = true) };
    },
    log: () => {},
    statusBar: (text) => void status.push(text),
    announce: (row) => void announced.push(row.id),
    canvasVisible: () => canvasVisible,
    open: (row) => {
      opened.push(row.id);
      session = reduce(session, MAIN, { type: "tourOpen", id: row.id }, tree, calls);
    },
  };
  return {
    status,
    announced,
    opened,
    setCanvasVisible: (visible: boolean) => (canvasVisible = visible),
    setRows: (r: TourRow[]) => (rows = r),
    setCounts: (c: Record<string, number>) => (counts = c),
    rows: () => rows,
    host,
    requests,
    events,
    dispatched,
    timers,
    setAnswer: (v: TourView) => (answer = v),
    refuse: (method: string, times: number) => void refusals.set(method, times),
    slept: () => slept,
    session: () => session,
    openTour: (id = "t-1") => void (session = reduce(session, MAIN, { type: "tourOpen", id }, tree, calls)),
    closeTour: (id = "t-1") => void (session = reduce(session, MAIN, { type: "closeContext", id: tourContextId(id) }, tree, calls)),
    asked: (method: string) => requests.filter(([m]) => m === method).length,
  };
}
const settle = () => new Promise((resolve) => setImmediate(resolve));

test("a tour that becomes the tour context is told to the core as open, asked for, and its stop is selected; closing tells the core it is not shown", async () => {
  const h = makeHost({ above: false });
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  assert.deepEqual(h.requests, [["vnoc/tourOpen", { id: "t-1", open: true }], ["vnoc/tour", { id: "t-1" }]]);
  assert.equal(h.session().contexts[tourContextId("t-1")].selected, "a.py::f", "the cover selects the first stop");
  assert.deepEqual(h.events.map(([name]) => name), ["tour"]);
  assert.equal((h.events[0][1] as { id: string }).id, "t-1");
  tours.sync(); // nothing changed: nothing is asked
  assert.equal(h.requests.length, 2);
  h.closeTour();
  tours.sync();
  await settle();
  assert.deepEqual(h.requests.slice(2), [["vnoc/tourOpen", { id: "t-1", open: false }]]);
  assert.deepEqual(h.events.at(-1), ["tour", { id: null, view: null }]);
  assert.equal(tourContext(h.session()), undefined);
});

test("a second tour tells the core the first is not shown and the second is", async () => {
  const h = makeHost({ above: false });
  const tours = new Tours(h.host);
  h.openTour("t-1");
  tours.sync();
  await settle();
  h.requests.length = 0;
  h.openTour("t-2");
  tours.sync();
  await settle();
  assert.deepEqual(h.requests, [["vnoc/tourOpen", { id: "t-1", open: false }], ["vnoc/tourOpen", { id: "t-2", open: true }], ["vnoc/tour", { id: "t-2" }]]);
});

test("a notice that names the open tour asks for it again; one that names another asks nothing, or the list when one is held", async () => {
  const h = makeHost({ above: false });
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  const base = h.asked("vnoc/tour");
  tours.toursChanged(["t-2"]);
  await settle();
  assert.deepEqual([h.asked("vnoc/tour"), h.asked("vnoc/tours")], [base, 0]);
  tours.toursChanged(["t-1"]);
  await settle();
  assert.deepEqual([h.asked("vnoc/tour"), h.asked("vnoc/tours")], [base + 1, 0]);
  await tours.list(); // a page listed: the list is held
  tours.toursChanged(["t-2"]);
  await settle();
  assert.deepEqual([h.asked("vnoc/tour"), h.asked("vnoc/tours")], [base + 1, 2], "the list is asked again, the tour is not");
  assert.deepEqual(h.events.filter(([name]) => name === "tours").length, 2);
});

test("a place from outside is taken for the open tour and moves the selection; the place of a tour that is not open is ignored", async () => {
  const h = makeHost({ above: false });
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  const before = h.events.length;
  tours.placeChanged("t-2", place("s2"));
  assert.equal(h.events.length, before, "a tour that is not on screen is not opened");
  tours.placeChanged("t-1", place("s2"));
  assert.equal(h.session().contexts[tourContextId("t-1")].selected, "a.py::g");
  const last = h.events.at(-1)!;
  assert.equal(last[0], "tour");
  assert.equal(((last[1] as { view: TourView }).view).place.at, "s2", "the pages are sent the view with the new place");
  await settle();
  assert.equal(h.asked("vnoc/tour"), 2, "the place came with the notice, and the core is asked once for its word");
  // a place on a stop with no node leaves nothing selected
  tours.placeChanged("t-1", place("s3"));
  assert.equal(h.session().contexts[tourContextId("t-1")].selected, null);
});

test("a page's move goes to the core, and the place it answers is taken as the place", async () => {
  const h = makeHost({ above: false });
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  const answerPlace = place("s2");
  (h.host as { request: unknown }).request = async (method: string, params: unknown) => {
    h.requests.push([method, params]);
    return answerPlace;
  };
  const got = await tours.go("t-1", "next-stop");
  assert.deepEqual(h.requests.at(-1), ["vnoc/tourGo", { id: "t-1", move: "next-stop" }]);
  assert.equal(got, answerPlace);
  assert.equal(h.session().contexts[tourContextId("t-1")].selected, "a.py::g");
  assert.equal(((await tours.get("t-1")) as TourView).place.at, "s2", "the host holds the open tour with its new place");
});

test("the 2-second re-read runs only when .vnoc/ is above the opened folder, and only while a tour is open", async () => {
  // .vnoc/ in the opened folder: the watcher sees it; no timer, ever
  const near = makeHost({ above: false });
  const nearTours = new Tours(near.host);
  near.openTour();
  nearTours.sync();
  await settle();
  nearTours.recheck();
  assert.equal(near.timers.length, 0);

  // .vnoc/ above it: a timer of 2 seconds while the tour is open, which asks `vnoc/tour` again
  const far = makeHost({ above: true });
  const farTours = new Tours(far.host);
  farTours.recheck();
  assert.equal(far.timers.length, 0, "no tour open: nothing to re-read");
  far.openTour();
  farTours.sync();
  await settle();
  assert.deepEqual(far.timers.map((t) => t.ms), [REREAD_MS]);
  assert.equal(REREAD_MS, 2000);
  const asked = far.asked("vnoc/tour");
  far.timers[0].run();
  await settle();
  assert.equal(far.asked("vnoc/tour"), asked + 1);
  // the answer is the same text: the pages are sent nothing, and nothing is dispatched again
  const events = far.events.length;
  far.timers[0].run();
  await settle();
  assert.equal(far.events.length, events);
  // a place moved by `vnoc tour go` in another process shows in the next read
  far.setAnswer(view("s2"));
  far.timers[0].run();
  await settle();
  assert.equal(far.session().contexts[tourContextId("t-1")].selected, "a.py::g");
  // the context closes: the timer is stopped, and starting `recheck` again starts none
  far.closeTour();
  farTours.sync();
  assert.equal(far.timers[0].stopped, true);
  farTours.recheck();
  assert.equal(far.timers.length, 1);
});

test("the git root becoming known starts the re-read of a tour that was opened before it", async () => {
  let above = false;
  const h = makeHost({ above: false });
  h.host.vnocAbove = () => above;
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  assert.equal(h.timers.length, 0);
  above = true;
  tours.recheck();
  assert.equal(h.timers.length, 1);
  tours.recheck();
  assert.equal(h.timers.length, 1, "once");
});

test("a core that started again is told the tour is shown, and asked for it again", async () => {
  const h = makeHost({ above: false });
  const tours = new Tours(h.host);
  tours.restarted(); // nothing open: nothing to say
  assert.equal(h.requests.length, 0);
  h.openTour();
  tours.sync();
  await settle();
  h.requests.length = 0;
  tours.restarted();
  await settle();
  assert.deepEqual(h.requests, [["vnoc/tourOpen", { id: "t-1", open: true }], ["vnoc/tour", { id: "t-1" }]]);
});

test("the window going tells the core the tour is not shown and stops the re-read", async () => {
  const h = makeHost({ above: true });
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  h.requests.length = 0;
  tours.dispose();
  assert.deepEqual(h.requests, [["vnoc/tourOpen", { id: "t-1", open: false }]]);
  assert.equal(h.timers[0].stopped, true);
});

test("a tour the core cannot find is held as unreadable, with the core's words, and nothing is selected", async () => {
  const h = makeHost({ above: false });
  (h.host as { request: unknown }).request = async (method: string) => {
    if (method === "vnoc/tour") throw new Error("no tour t-1");
    return place("cover");
  };
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  assert.deepEqual(h.events.at(-1), ["tour", { id: "t-1", view: { unreadable: "no tour t-1" } }]);
  assert.equal(h.session().contexts[tourContextId("t-1")].selected, null);
});

// ── the tour read while it is written (docs/26-tours/05-on-screen.md §3, design 04 §6) ───────────────────────────────────

const at = (at: string, stopNo: number, of: number) => place(at, { position: { stop: stopNo, of, step: 1, steps: 1 } });
const row = (id: string, over: Partial<TourRow> = {}): TourRow => ({ id, folder: "private", readable: true, title: `Tour ${id}`, state: "writing", quiet: false, root: null, place: null, offers: null, words: "", state_word: "", ...over });

test("the status bar item says `▶ Tour 3/10` from the place the core gave while a tour is open, follows a move, and goes when the tour closes", async () => {
  const h = makeHost({ above: false, answer: view("s2", { place: at("s2", 2, 3) }) });
  const tours = new Tours(h.host);
  assert.deepEqual(h.status, [], "no tour is open: nothing is said");
  h.openTour();
  tours.sync();
  await settle();
  assert.deepEqual(h.status, ["▶ Tour", "▶ Tour 2/3"], "open, then the place the core answered");
  tours.placeChanged("t-1", at("s3", 3, 3));
  assert.equal(h.status.at(-1), "▶ Tour 3/3");
  tours.placeChanged("t-1", at("s3", 3, 3));
  assert.equal(h.status.length, 3, "the same text is not said again");
  h.closeTour();
  tours.sync();
  assert.equal(h.status.at(-1), null, "no tour open: the item is hidden");
});

test("the status bar item says what the agent is doing while it writes, and `no news` when the view says the file is quiet", async () => {
  const written = view("s2", { state: "writing", written: 2, planned: 8, of: 10, writing: "s3", place: at("s2", 2, 10) });
  const h = makeHost({ above: false, answer: written });
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  assert.equal(h.status.at(-1), "▶ Tour 2/10 · writing 3/10");
  h.setAnswer({ ...written, quiet: true });
  tours.toursChanged(["t-1"]);
  await settle();
  assert.equal(h.status.at(-1), "▶ Tour 2/10 · no news", "the core said the file was quiet");
});

test("a tour that appears while the window is open is announced once, when it is not opened for the reader; nothing already open is replaced", async () => {
  const h = makeHost({ above: false, rows: [row("t-0", { state: "finished" })] });
  const tours = new Tours(h.host);
  tours.start();
  await settle();
  assert.deepEqual(h.announced, [], "the tours that were there are not announced");
  // the canvas is hidden: the notification, and nothing opens
  h.setRows([row("t-1"), row("t-0", { state: "finished" })]);
  tours.toursChanged(["t-1"]);
  await settle();
  assert.deepEqual(h.announced, ["t-1"]);
  tours.toursChanged(["t-1"]); // the agent adds a stop: the file changes again
  await settle();
  assert.deepEqual(h.announced, ["t-1"], "once per tour");
  assert.equal(tourContext(h.session()), undefined, "nothing was opened");
  assert.deepEqual(h.opened, []);
  // a canvas that is showing a tour is told too (design 05 §5): a second tour while one is open is announced, once; the open tour stays
  h.openTour("t-0");
  h.setCanvasVisible(true);
  h.setRows([row("t-2"), row("t-1"), row("t-0", { state: "finished" })]);
  tours.toursChanged(["t-2"]);
  await settle();
  assert.deepEqual(h.announced, ["t-1", "t-2"]);
  assert.deepEqual(h.opened, [], "a tour is open: the new one does not replace it");
  tours.toursChanged(["t-2"]);
  await settle();
  assert.deepEqual(h.announced, ["t-1", "t-2"], "once per tour");
});

test("W11: the canvas visible and no tour open: a tour that appears and is being written becomes the tour context; with one open, or the canvas hidden, it is announced", async () => {
  assert.equal(appearance({ visible: true, tourOpen: false }), "open");
  assert.equal(appearance({ visible: true, tourOpen: true }), "notify", "a tour is open, whether or not the canvas is showing it: the second tour is announced");
  assert.equal(appearance({ visible: false, tourOpen: false }), "notify");
  assert.equal(appearance({ visible: false, tourOpen: true }), "notify");
  // through the holder
  const h = makeHost({ above: false, rows: [row("t-0", { state: "finished" })], canvasVisible: true });
  const tours = new Tours(h.host);
  tours.start();
  await settle();
  h.setRows([row("t-1"), row("t-0", { state: "finished" })]);
  tours.toursChanged(["t-1"]);
  await settle();
  assert.deepEqual(h.opened, ["t-1"]);
  assert.deepEqual(h.announced, [], "opened, not announced");
  assert.equal(tourContext(h.session())?.tour, "t-1");
  h.setRows([row("t-2"), row("t-1"), row("t-0", { state: "finished" })]);
  tours.toursChanged(["t-2"]);
  await settle();
  assert.deepEqual(h.opened, ["t-1"], "one is open now: it is not replaced");
  assert.deepEqual(h.announced, ["t-2"]);
  // two at once, none open: the first opens, the second is announced
  const g = makeHost({ above: false, rows: [row("t-0", { state: "finished" })], canvasVisible: true });
  const more = new Tours(g.host);
  more.start();
  await settle();
  g.setRows([row("t-1"), row("t-2"), row("t-0", { state: "finished" })]);
  more.toursChanged(["t-1", "t-2"]);
  await settle();
  assert.deepEqual([g.opened, g.announced], [["t-1"], ["t-2"]]);
});

test("the list is asked with the ids it holds: the first list asks twice, plain and then with its ids, and a later one asks once", async () => {
  const h = makeHost({ above: false, rows: [row("t-1", { state: "finished" }), row("t-1", { folder: "project", state: "finished" }), row("t-2", { state: "finished" }), row("t-3", { readable: false })] });
  const tours = new Tours(h.host);
  const asked = () => h.requests.filter(([m]) => m === "vnoc/tours").map(([, p]) => p);
  await tours.list();
  assert.deepEqual(asked(), [undefined, { check: ["t-1", "t-2"] }], "plain, then the readable ids, each once");
  assert.equal(h.events.filter(([name]) => name === "tours").length, 2, "the plain list is sent at once, then the checked one");
  await tours.list();
  assert.deepEqual(asked().slice(2), [{ check: ["t-1", "t-2"] }], "the rows are held: one ask, with their ids");
  // a tour that appears: asked once for what is held, then again with it
  h.setRows([row("t-9", { state: "finished" }), ...h.rows()]);
  await tours.list();
  assert.deepEqual(asked().slice(3), [{ check: ["t-1", "t-2"] }, { check: ["t-9", "t-1", "t-2"] }]);
  // `on` is the node's tours: nothing is held, and no check
  assert.deepEqual(readableIds([row("a"), row("a", { folder: "project" }), row("b", { readable: false })]), ["a"]);
  await tours.list({ on: "a.py::f" });
  assert.deepEqual(asked().at(-1), { on: "a.py::f" });
});

test("the page's tourCode is the core's, passed through", async () => {
  const h = makeHost({ above: false });
  const tours = new Tours(h.host);
  await tours.code("t-1", "s2");
  assert.deepEqual(h.requests.at(-1), ["vnoc/tourCode", { id: "t-1", stop: "s2" }]);
});

test("the open tour is asked for again every 30 seconds only while it is being written", async () => {
  assert.equal(QUIET_CHECK_MS, 30_000);
  assert.deepEqual(["writing", "stopping", "stopped", "finished"].map((s) => shouldCheckQuiet(s as TourView["state"])), [true, true, false, false]);
  assert.equal(shouldCheckQuiet(null), false);
  const h = makeHost({ above: false, answer: view("s1", { state: "writing", writing: "s3" }), rows: [row("t-1")] });
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  assert.deepEqual(h.timers.map((t) => t.ms), [QUIET_CHECK_MS]);
  const [tour, list] = [h.asked("vnoc/tour"), h.asked("vnoc/tours")];
  h.timers[0].run();
  await settle();
  assert.deepEqual([h.asked("vnoc/tour"), h.asked("vnoc/tours")], [tour + 1, list], "a quiet tour changes no file: the tour is asked, not the list");
  // the core says it is quiet now: the pages are sent it
  h.setAnswer(view("s1", { state: "writing", writing: "s3", quiet: true }));
  h.timers[0].run();
  await settle();
  assert.equal(((h.events.at(-1)![1]) as { view: TourView }).view.quiet, true);
  // the tour is stopped: nothing to wait for
  h.setAnswer(view("s1", { state: "stopped" }));
  tours.toursChanged(["t-1"]);
  await settle();
  assert.equal(h.timers[0].stopped, true);
  // and closed
  const g = makeHost({ above: false, answer: view("s1", { state: "writing", writing: "s3" }) });
  const other = new Tours(g.host);
  g.openTour();
  other.sync();
  await settle();
  g.closeTour();
  other.sync();
  assert.equal(g.timers[0].stopped, true);
});

test("■ Stop is the core's halt, and the tour is asked for again so that the state says stopping", async () => {
  const h = makeHost({ above: false, answer: view("s1", { state: "writing", writing: "s3" }) });
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  h.setAnswer(view("s1", { state: "stopping" }));
  await tours.halt("t-1");
  assert.deepEqual(h.requests.filter(([m]) => m === "vnoc/tourHalt"), [["vnoc/tourHalt", { id: "t-1" }]]);
  assert.equal(((await tours.get("t-1")) as TourView).state, "stopping", "the pages are sent the state the core has now");
});

test("the page's tourCalls is the core's vnoc/tourCalls for that tour", async () => {
  const h = makeHost({ above: false });
  const tours = new Tours(h.host);
  await tours.calls("t-1");
  assert.deepEqual(h.requests.at(-1), ["vnoc/tourCalls", { id: "t-1" }]);
});

test("▶ N: the counts are asked at the start, again on toursChanged and on indexChanged, and the pages are told only when the answer changed", async () => {
  const h = makeHost({ above: false, counts: { "a.py::f": 2 } });
  const tours = new Tours(h.host);
  const countEvents = () => h.events.filter(([name]) => name === "tourCounts");
  const asked = () => h.requests.filter(([m]) => m === "vnoc/tourCounts").length;
  tours.start();
  await settle();
  assert.equal(asked(), 1);
  assert.deepEqual(countEvents().map(([, d]) => d), [{ counts: { "a.py::f": 2 } }]);
  tours.toursChanged(["t-9"]); // any tour may have come or gone
  await settle();
  assert.equal(asked(), 2);
  assert.equal(countEvents().length, 1, "the same answer tells nobody");
  h.setCounts({ "a.py::f": 1 });
  tours.toursChanged(["t-9"]);
  await settle();
  assert.deepEqual(countEvents().at(-1)?.[1], { counts: { "a.py::f": 1 } });
  h.setCounts({ "b.py::g": 1 }); // the structure's keys moved
  tours.indexChanged();
  await settle();
  assert.equal(asked(), 4);
  assert.deepEqual(countEvents().at(-1)?.[1], { counts: { "b.py::g": 1 } });
  assert.deepEqual(await tours.countsOf(), { counts: { "b.py::g": 1 } }, "a page that starts later is given what the host holds, without asking again");
  assert.equal(asked(), 4);
});

test("a page that asks for the counts before any were asked gets the core's answer; the index changing before that asks for them", async () => {
  const h = makeHost({ above: false, counts: { "a.py::f": 3 } });
  const tours = new Tours(h.host);
  tours.indexChanged();
  await settle();
  assert.equal(h.asked("vnoc/tourCounts"), 1, "none were held, and they are asked for");
  assert.deepEqual(await tours.countsOf(), { counts: { "a.py::f": 3 } });
});

// ── what the core says to ask again ──

test("the list, asked while the first build is held, is asked again until it is answered; the pages are given the core's words and then none", async () => {
  const h = makeHost({ above: false, rows: [{ id: "t-1", folder: "private", readable: false, problem: "x", quiet: false, root: null, place: null, offers: null, words: "w", state_word: "" }] });
  h.refuse("vnoc/tours", 3);
  const tours = new Tours(h.host);
  const rows = await tours.list();
  assert.equal(rows.length, 1);
  assert.equal(h.asked("vnoc/tours"), 4);
  assert.equal(h.slept(), 3);
  const waiting = h.events.filter(([n]) => n === "toursWaiting").map(([, d]) => (d as { words: string | null }).words);
  assert.deepEqual(waiting, [...Array(3).fill("the index is being read and is not ready yet: ask again"), null]);
});

test("start asks the list and the counts again until the core answers, and holds them", async () => {
  const h = makeHost({ above: false, rows: [], counts: { "a.py::f": 1 } });
  h.refuse("vnoc/tours", 2);
  h.refuse("vnoc/tourCounts", 5);
  const tours = new Tours(h.host);
  tours.start();
  for (let i = 0; i < 20; i++) await settle();
  assert.equal(h.asked("vnoc/tours"), 3);
  assert.equal(h.asked("vnoc/tourCounts"), 6);
  assert.deepEqual(await tours.countsOf(), { counts: { "a.py::f": 1 } });
  assert.equal(h.asked("vnoc/tourCounts"), 6, "held");
});

test("the open tour is asked for again while the core says to, and no more once it is closed", async () => {
  const h = makeHost({ above: false });
  h.refuse("vnoc/tour", 1_000_000);
  h.host.sleep = async () => void (await settle()); // one turn of the event loop for each wait: the test can look in between
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  for (let i = 0; i < 5; i++) await settle();
  assert.ok(h.asked("vnoc/tour") > 2, "asked again");
  assert.equal(tours.heldTour(), null, "no refusal is shown as the tour");
  assert.equal(h.events.some(([n]) => n === "tour"), false);
  h.closeTour();
  tours.sync();
  await settle();
  const asked = h.asked("vnoc/tour");
  for (let i = 0; i < 5; i++) await settle();
  assert.equal(h.asked("vnoc/tour"), asked, "not wanted any more: nothing more is asked");
});

test("tourCode and a dry tourPin are asked again; a pin with a commit is asked once", async () => {
  const h = makeHost({ above: false });
  const tours = new Tours(h.host);
  h.refuse("vnoc/tourCode", 2);
  await tours.code("t-1", "s1");
  assert.equal(h.asked("vnoc/tourCode"), 3);
  h.refuse("vnoc/tourPin", 2);
  await tours.pin({ id: "t-1", dry: true });
  assert.equal(h.asked("vnoc/tourPin"), 3);
  h.refuse("vnoc/tourPin", 1);
  await assert.rejects(tours.pin({ id: "t-1", commit: {} }), /ask again/);
  assert.equal(h.asked("vnoc/tourPin"), 4);
});

test("a failure that is not an ask again is the caller's, as before", async () => {
  const h = makeHost({ above: false });
  const tours = new Tours(h.host);
  h.host.request = (async () => {
    throw new Error("no tour t-9");
  }) as ToursDeps["request"];
  await assert.rejects(tours.code("t-9", "s1"), /no tour t-9/);
  assert.equal(h.slept(), 0);
});

test("Commit and Pin… chosen in the host is told to the pages and held for one that starts later, taken once", () => {
  const h = makeHost({ above: false, answer: view("cover") });
  const tours = new Tours(h.host);
  tours.askDialog("t-1", "Retry charge");
  assert.deepEqual(h.events.at(-1), ["tourDialog", { id: "t-1", title: "Retry charge" }]);
  assert.deepEqual(tours.takeDialog(), { id: "t-1", title: "Retry charge" });
  assert.equal(tours.takeDialog(), null, "taken once");
});

// ── T0i: an answer that was on its way during a move does not take the reader back ───────────────────────────────────────

/** A core that answers `vnoc/tour` and `vnoc/tourGo` when the test says so, one request at a time; every other request is answered as `makeHost` does. */
function heldCore(h: ReturnType<typeof makeHost>) {
  type Held = { method: string; params: unknown; sent: number; done: boolean; answer(v: unknown): void; fail(e: Error): void };
  const all: Held[] = [];
  const base = h.host.request as (method: string, params: unknown) => Promise<unknown>;
  h.host.request = ((method: string, params: unknown) => {
    if (method !== "vnoc/tour" && method !== "vnoc/tourGo") return base(method, params);
    h.requests.push([method, params]);
    return new Promise<unknown>((resolve, reject) => {
      const held: Held = { method, params, sent: all.length + 1, done: false, answer: (v) => ((held.done = true), resolve(v)), fail: (e) => ((held.done = true), reject(e)) };
      all.push(held);
    });
  }) as ToursDeps["request"];
  const pending = (method: string) => all.filter((x) => x.method === method && !x.done);
  return {
    all,
    pending,
    /** answers every request of `method` that is waiting now, with `what(request)` */
    async answerNow(method: string, what: (r: Held) => unknown) {
      for (const r of pending(method)) r.answer(what(r));
      await settle();
    },
    /** answers what is asked, the newest request first, until nothing is waiting (the core's word is `what`) */
    async drain(method: string, what: (r: Held) => unknown) {
      for (let turns = 0; turns < 20; turns++) {
        await settle();
        const last = pending(method).at(-1);
        if (!last) return;
        last.answer(what(last));
      }
      assert.fail(`${method} is asked again and again`);
    },
  };
}
/** The places the pages were told of the tour, in order. */
const toldPlaces = (h: ReturnType<typeof makeHost>) =>
  h.events.filter(([n]) => n === "tour").map(([, d]) => (d as { view: Partial<TourView> | null }).view).filter((v): v is TourView => !!v && "place" in v).map((v) => v.place.at);
const lastTold = (h: ReturnType<typeof makeHost>) => h.events.filter(([n]) => n === "tour").at(-1)![1] as { id: string | null; view: TourView };
/** After `at`, the pages are never taken back to anything else. */
const neverBackFrom = (places: string[], at: string) => assert.deepEqual(places.slice(places.indexOf(at)).filter((p) => p !== at), [], `told ${places.join(" → ")}`);

/** A window with a tour open and its first read answered `cover`. */
async function openedAt(over: Partial<TourView> = {}) {
  const h = makeHost({ above: false });
  const core = heldCore(h);
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  await core.answerNow("vnoc/tour", () => view("cover", over));
  return { h, core, tours };
}

for (const how of ["a move", "the agent's move"] as const) {
  /** the move, answered by the core now (a page's `tourGo`), or told by it (the agent's `vnoc tour go`) */
  const moved = async (tours: Tours, core: ReturnType<typeof heldCore>, to: string) => {
    if (how === "the agent's move") return tours.placeChanged("t-1", place(to));
    const gone = tours.go("t-1", to as never);
    await settle();
    await core.answerNow("vnoc/tourGo", () => place(to));
    await gone;
  };

  test(`A${how === "a move" ? "" : "/D"}: a re-read is in flight, ${how} is answered, then the re-read answers with the old place: the pages end on the new place, with the re-read's other content`, async () => {
    const { h, core, tours } = await openedAt();
    tours.toursChanged(["t-1"]); // the re-read
    await settle();
    assert.equal(core.pending("vnoc/tour").length, 1, "in flight");
    await moved(tours, core, "s1");
    await core.answerNow("vnoc/tour", () => view("cover", { title: "New title" })); // sent before the move, answered after
    await core.drain("vnoc/tour", () => view("s1", { title: "New title" })); // what the host asks for after, the core's word now
    const end = lastTold(h).view;
    assert.equal(end.place.at, "s1", `told ${toldPlaces(h).join(" → ")}`);
    assert.equal(end.title, "New title");
    neverBackFrom(toldPlaces(h), "s1");
    assert.equal(((await tours.get("t-1")) as TourView).place.at, "s1");
  });

  test(`B${how === "a move" ? "" : "/D"}: the first read is in flight, ${how} is answered, then the read answers the cover: the pages end on the new place`, async () => {
    const h = makeHost({ above: false });
    const core = heldCore(h);
    const tours = new Tours(h.host);
    h.openTour();
    tours.sync();
    await settle();
    assert.equal(core.pending("vnoc/tour").length, 1, "the first read is in flight");
    await moved(tours, core, "s1");
    await core.answerNow("vnoc/tour", () => view("cover"));
    await core.drain("vnoc/tour", () => view("s1"));
    assert.equal(lastTold(h).view.place.at, "s1", `told ${toldPlaces(h).join(" → ")}`);
    neverBackFrom(toldPlaces(h), "s1");
    assert.equal(h.session().contexts[tourContextId("t-1")].selected, "a.py::f", "the selection follows s1");
  });
}

test("C: `get` while the first read is in flight, then a move: what the page is given does not end on the cover", async () => {
  const h = makeHost({ above: false });
  const core = heldCore(h);
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  const got = tours.get("t-1");
  await settle();
  const move = tours.go("t-1", "s1");
  await settle();
  await core.answerNow("vnoc/tourGo", () => place("s1"));
  await move;
  await core.answerNow("vnoc/tour", () => view("cover")); // the read, and `get`'s own if it sends one: both were on their way during the move
  await core.drain("vnoc/tour", () => view("s1"));
  assert.equal(((await got) as TourView).place.at, "s1", "the page's own read");
  assert.equal(((await tours.get("t-1")) as TourView).place.at, "s1");
  assert.equal(lastTold(h).view.place.at, "s1", `told ${toldPlaces(h).join(" → ")}`);
});

test("E: a move that fails lets the next one go, and gives no place; moves are sent one after the other", async () => {
  const { h, core, tours } = await openedAt();
  const first = tours.go("t-1", "s1");
  const second = tours.go("t-1", "s2");
  await settle();
  assert.deepEqual(core.pending("vnoc/tourGo").map((r) => (r.params as { move: string }).move), ["s1"], "the second waits for the first");
  const before = toldPlaces(h).length;
  core.pending("vnoc/tourGo")[0].fail(new Error("the core refused"));
  await assert.rejects(first, /the core refused/);
  await settle();
  assert.equal(toldPlaces(h).length, before, "a failed move tells no place");
  assert.deepEqual(core.pending("vnoc/tourGo").map((r) => (r.params as { move: string }).move), ["s2"], "the next one goes");
  core.pending("vnoc/tourGo")[0].answer(place("s2"));
  assert.equal((await second).at, "s2");
  await core.drain("vnoc/tour", () => view("s2"));
  assert.equal(lastTold(h).view.place.at, "s2");
});

test("E: a different tour opened meanwhile is given no place of the first, from a move or from a read", async () => {
  const { h, core, tours } = await openedAt();
  const move = tours.go("t-1", "s1");
  tours.toursChanged(["t-1"]); // a read of t-1 is in flight too
  await settle();
  h.openTour("t-2");
  tours.sync();
  await settle();
  await core.answerNow("vnoc/tour", (r) => ((r.params as { id: string }).id === "t-2" ? view("cover", { id: "t-2" }) : view("s1")));
  core.pending("vnoc/tourGo")[0].answer(place("s1"));
  await move;
  await core.drain("vnoc/tour", (r) => ((r.params as { id: string }).id === "t-2" ? view("cover", { id: "t-2" }) : view("s1")));
  const open = lastTold(h);
  assert.deepEqual([open.id, open.view.place.at], ["t-2", "cover"], `told ${toldPlaces(h).join(" → ")}`);
  assert.equal((tours.heldTour() as TourView).place.at, "cover");
  // the first tour is opened again: it is given what the core says, not what t-2 had
  h.closeTour("t-2");
  tours.sync();
  h.openTour("t-1");
  tours.sync();
  await settle();
  await core.drain("vnoc/tour", () => view("s1"));
  assert.equal(lastTold(h).view.place.at, "s1");
});

test("F: the same tour closed and opened again: a move answered after counts for the second opening, and the first opening's read answering late is dropped", async () => {
  const { h, core, tours } = await openedAt();
  tours.toursChanged(["t-1"]); // a read of the first opening, in flight
  await settle();
  const late = core.pending("vnoc/tour")[0];
  const move = tours.go("t-1", "s1");
  await settle();
  h.closeTour();
  tours.sync();
  h.openTour();
  tours.sync();
  await settle();
  core.pending("vnoc/tourGo")[0].answer(place("s1"));
  await move;
  const second = core.pending("vnoc/tour").find((r) => r !== late)!;
  second.answer(view("cover")); // the second opening's first read, sent while the move was in flight
  await settle();
  late.answer(view("cover", { title: "the first opening" })); // the first opening's read, answering last
  await settle();
  await core.drain("vnoc/tour", () => view("s1"));
  const end = lastTold(h).view;
  assert.deepEqual([end.place.at, end.title], ["s1", "T"], `told ${toldPlaces(h).join(" → ")}`);
});

test("G: two reads of the open tour are never in flight together, so the older answering last does not leave its content", async () => {
  const h = makeHost({ above: false });
  const core = heldCore(h);
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  tours.toursChanged(["t-1"]);
  tours.toursChanged(["t-1"]);
  await settle();
  // the newest request is answered first
  await core.drain("vnoc/tour", (r) => view("cover", { title: `read ${r.sent}` }));
  const asked = core.all.filter((x) => x.method === "vnoc/tour").length;
  assert.equal(lastTold(h).view.title, `read ${asked}`, "the newest read's content stays");
  assert.ok(asked <= 3, `one read and one more after it, not one for each ask (${asked})`);
});

test("H: moves from two pages are sent one after the other, so the answers cannot come in the other order: the second move's place stays", async () => {
  const { h, core, tours } = await openedAt();
  void tours.go("t-1", "s1");
  void tours.go("t-1", "s2");
  await core.drain("vnoc/tourGo", (r) => place((r.params as { move: string }).move));
  await core.drain("vnoc/tour", () => view("s2"));
  assert.deepEqual(core.all.filter((x) => x.method === "vnoc/tourGo").map((x) => (x.params as { move: string }).move), ["s1", "s2"]);
  assert.equal(lastTold(h).view.place.at, "s2", `told ${toldPlaces(h).join(" → ")}`);
});

test("I: the agent's place arriving after a move was answered, the core being on the move's place: the pages end there", async () => {
  const { h, core, tours } = await openedAt();
  const move = tours.go("t-1", "s2");
  await settle();
  core.pending("vnoc/tourGo")[0].answer(place("s2"));
  await move;
  tours.placeChanged("t-1", place("s1")); // the notice of an older move of the agent's, late
  await core.drain("vnoc/tour", () => view("s2")); // the core is at s2
  assert.equal(lastTold(h).view.place.at, "s2", `told ${toldPlaces(h).join(" → ")}`);
});

test("J: a `get` waiting for the first read ends when the tour closes; a read that fails makes it reject", async () => {
  const h = makeHost({ above: false });
  const core = heldCore(h);
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  const got = tours.get("t-1");
  let ended: unknown = "waiting";
  void got.then((v) => (ended = v), (e) => (ended = e));
  await settle();
  h.closeTour();
  tours.sync();
  await settle();
  // what it asked for itself, if it did, is the core's to answer; the first read's answer is not waited for
  const first = core.pending("vnoc/tour")[0];
  for (const r of core.pending("vnoc/tour").slice(1)) r.answer(view("cover"));
  await settle();
  assert.notEqual(ended, "waiting", "the tour closed: the wait ended");
  first.answer(view("cover"));

  const h2 = makeHost({ above: false });
  const core2 = heldCore(h2);
  const tours2 = new Tours(h2.host);
  h2.openTour();
  tours2.sync();
  await settle();
  const failing = tours2.get("t-1");
  const rejected = assert.rejects(failing, /the core is gone/);
  await settle();
  for (const r of core2.pending("vnoc/tour")) r.fail(new Error("the core is gone"));
  await rejected;
});

test("a core that started again leaves no move and no read counted in flight: the next read is the core's word, and the next move is sent", async () => {
  const { h, core, tours } = await openedAt();
  tours.toursChanged(["t-1"]); // a read in flight
  void tours.go("t-1", "s1").catch(() => undefined); // and a move, which the old core will never answer
  void tours.go("t-1", "s2").catch(() => undefined); // waiting behind it
  await settle();
  tours.restarted();
  await settle();
  // the new core is asked at once, whatever the old one was asked
  const reread = core.pending("vnoc/tour").at(-1)!;
  assert.equal(core.pending("vnoc/tour").length, 2, "the old read, and the one the new core is asked");
  reread.answer(view("s3"));
  await settle();
  assert.equal(lastTold(h).view.place.at, "s3", "no move is counted in flight: the read's place is the core's word");
  // a move is sent now, and not after the old one
  const move = tours.go("t-1", "s1");
  await settle();
  assert.deepEqual(core.pending("vnoc/tourGo").map((r) => (r.params as { move: string }).move), ["s1", "s1"], "the old move, and the new one");
  core.pending("vnoc/tourGo")[1].answer(place("s1"));
  await move;
  await core.drain("vnoc/tour", () => view("s1"));
  assert.equal(lastTold(h).view.place.at, "s1");
  // the old core's late answers change nothing
  core.pending("vnoc/tourGo")[0].answer(place("s2"));
  await settle();
  assert.equal(lastTold(h).view.place.at, "s1");
  assert.equal(core.pending("vnoc/tourGo").length, 0, "the move that waited behind it is not sent to the new core");
});

// ── T0i2: the guards of T0i, each with a test ────────────────────────────────────────────────────────────────────────────

test("T0i2: a read that a move overlapped is read once more, and the pages end on the core's place of then, not on the one held", async () => {
  const { h, core, tours } = await openedAt();
  tours.toursChanged(["t-1"]); // a read in flight
  await settle();
  const move = tours.go("t-1", "s1");
  await settle();
  core.pending("vnoc/tourGo")[0].answer(place("s1"));
  await move;
  const before = core.all.filter((x) => x.method === "vnoc/tour").length;
  await core.answerNow("vnoc/tour", () => view("cover", { title: "New title" })); // overlapped: its content, with s1
  // the core's place is another one by now (the agent moved it, and its notice has not come)
  await core.drain("vnoc/tour", () => view("s2", { title: "New title" }));
  assert.ok(core.all.filter((x) => x.method === "vnoc/tour").length > before, "one more read was sent");
  assert.equal(lastTold(h).view.place.at, "s2", `told ${toldPlaces(h).join(" → ")}`);
});

for (const how of ["answers", "fails"] as const) {
  test(`T0i2: the first opening's read that ${how} after the second opening's read was taken tells the pages nothing and sends no read`, async () => {
    const { h, core, tours } = await openedAt();
    tours.toursChanged(["t-1"]);
    tours.toursChanged(["t-1"]); // a read of the first opening in flight, and one more wanted after it
    await settle();
    const late = core.pending("vnoc/tour")[0];
    h.closeTour();
    tours.sync();
    h.openTour();
    tours.sync();
    await settle();
    const second = core.pending("vnoc/tour").find((r) => r !== late)!;
    second.answer(view("cover", { title: "second opening" }));
    await settle();
    const [sent, told] = [core.all.length, h.events.length];
    if (how === "answers") late.answer(view("s2", { title: "first opening" }));
    else late.fail(new Error("the first opening's read failed"));
    await settle();
    assert.equal(h.events.length, told, "the pages are told nothing by it");
    assert.equal(core.all.length, sent, "no read is sent for it");
    assert.equal(lastTold(h).view.title, "second opening");
  });
}

test("T0i2: the read that ends after a move ended is sent when the last move ends: one more read, and its content is taken", async () => {
  const { h, core, tours } = await openedAt();
  tours.toursChanged(["t-1"]);
  await settle();
  const move = tours.go("t-1", "s1"); // asked while the read is in flight; not answered yet
  await settle();
  await core.answerNow("vnoc/tour", () => view("cover")); // overlapped, and a move is still in flight: no read is sent yet
  assert.equal(core.pending("vnoc/tour").length, 0, "nothing is sent while the move is in flight");
  core.pending("vnoc/tourGo")[0].answer(place("s1"));
  await move;
  await settle();
  assert.equal(core.pending("vnoc/tour").length, 1, "the move ended: the read that was wanted is sent");
  core.pending("vnoc/tour")[0].answer(view("s1", { title: "Later" }));
  await settle();
  assert.deepEqual([lastTold(h).view.place.at, lastTold(h).view.title], ["s1", "Later"]);
});

test("T0i2: a read of the core that went, waiting to ask again, does not ask the new core: it is sent one read, not two, and the waiting words are cleared", async () => {
  const h = makeHost({ above: false });
  h.refuse("vnoc/tour", 1); // the old core says "ask again" to the first read
  const sleeps: (() => void)[] = [];
  h.host.sleep = () => new Promise<void>((wake) => sleeps.push(wake));
  const tours = new Tours(h.host);
  h.openTour();
  tours.sync();
  await settle();
  assert.equal(h.asked("vnoc/tour"), 1);
  assert.equal(sleeps.length, 1, "the read waits to ask again");
  const waiting = () => h.events.filter(([n]) => n === "toursWaiting").map(([, d]) => (d as { words: string | null }).words);
  assert.notEqual(waiting().at(-1), null, "the pages are given the core's words");
  tours.restarted(); // the new core: the read is made again at once
  await settle();
  assert.equal(h.asked("vnoc/tour"), 2, "the new core is asked");
  sleeps[0](); // the old read wakes
  await settle();
  assert.equal(h.asked("vnoc/tour"), 2, "the old read did not ask the new core too");
  assert.equal(waiting().at(-1), null, "the waiting words are cleared");
});
