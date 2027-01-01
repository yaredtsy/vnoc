import assert from "node:assert/strict";
import { test } from "node:test";

import { createDialogs } from "../server/editor/dialogs.ts";
import { filterRows } from "../shell/lists.ts";
import type { ToShell } from "../wire.ts";

// What the window asks and the shell answers, by number.

function dialogs() {
  const sent: ToShell[] = [];
  const lines: string[] = [];
  const busy: boolean[] = [];
  let there = true;
  const d = createDialogs({ tell: (m) => sent.push(m), there: () => there, log: (line) => lines.push(line), busy: (is) => busy.push(is) });
  /** the last one sent, and its number */
  const last = () => sent.at(-1) as Extract<ToShell, { ask: number }>;
  return { d, sent, lines, busy, last, gone: () => (there = false) };
}

test("a message is answered with its button, and only with one it has", async () => {
  const { d, last, lines } = dialogs();
  const said = d.say("info", "Hello <b>.", ["Open Tour"]);
  assert.deepEqual(last(), { ask: 1, kind: "say", level: "info", text: "Hello <b>.", buttons: ["Open Tour"] });
  d.receive({ answer: 1, value: "Open Tour" });
  assert.equal(await said, "Open Tour");
  assert.deepEqual(lines, ["info: Hello <b>."]);

  const other = d.say("warn", "Two");
  d.receive({ answer: 2, value: "Delete everything" });
  assert.equal(await other, undefined);
});

test("a question is Cancel unless a button of its own was pressed; a number that is not open is nothing", async () => {
  const { d, last } = dialogs();
  const asked = d.confirm("Add an ID?", ["Add doc", "Add without ID"], "detail", true);
  assert.deepEqual(last(), { ask: 1, kind: "confirm", text: "Add an ID?", buttons: ["Add doc", "Add without ID"], detail: "detail", warn: true });
  d.receive({ answer: 7, value: "Add doc" });
  d.receive({ answer: 1 });
  assert.equal(await asked, undefined);
});

test("with no tab, nothing is asked: a message is a line in the log", async () => {
  const { d, sent, lines, gone } = dialogs();
  gone();
  assert.equal(await d.say("error", "It broke."), undefined);
  assert.equal(await d.confirm("Sure?", ["Yes"]), undefined);
  assert.equal(await d.pick([{ label: "a" }], { title: "One" }), undefined);
  assert.equal(await d.input({ value: "", words: () => ({ title: "t", prompt: "p" }) }), undefined);
  assert.deepEqual(sent, []);
  assert.equal(lines[0], "error: It broke.");
});

test("the tab goes, or the project closes: every open question is undefined", async () => {
  const { d } = dialogs();
  const all = [d.say("error", "a"), d.confirm("b", ["Yes"]), d.pick([{ label: "c" }], { title: "c" }), d.input({ value: "", words: () => ({ title: "t", prompt: "p" }) })];
  d.close();
  assert.deepEqual(await Promise.all(all), [undefined, undefined, undefined, undefined]);
  d.receive({ answer: 2, value: "Yes" });
});

test("a list: the item at the answered index, not a heading; the row the person is on is told", async () => {
  const { d, last } = dialogs();
  const on: string[] = [];
  const items = [{ label: "on x", heading: true }, { label: "one", node: 1 }, { label: "two", detail: "d" }];
  const picked = d.pick(items, { title: "Pick", match: ["detail"], onActive: (item) => on.push(item.label) });
  const shown = (last() as Extract<ToShell, { kind: "pick" }>).items;
  assert.deepEqual(Object.keys(shown[1]), ["label", "description", "detail", "icon", "heading", "picked"], "nothing else the item holds goes out");
  d.receive({ active: 1, value: 2 });
  d.receive({ active: 1, value: 0 });
  d.receive({ active: 1, value: 99 });
  assert.deepEqual(on, ["two"]);
  d.receive({ answer: 1, value: 1 });
  assert.equal(await picked, items[1]);

  const heading = d.pick(items, { title: "Pick" });
  d.receive({ answer: 2, value: 0 });
  assert.equal(await heading, undefined);
});

test("a box: the words of each text are sent with it; a text with a problem stays in the box", async () => {
  const { d, sent, last } = dialogs();
  const typed = d.input({ value: "Overview", words: (text, choice) => ({ title: `kind ${choice % 2}`, prompt: "p", problem: text ? undefined : "A doc needs a title" }) });
  assert.deepEqual(last(), { ask: 1, kind: "input", value: "Overview", words: { title: "kind 0", prompt: "p", problem: undefined }, at: { value: "Overview", choice: 0 } });
  d.receive({ typing: 1, value: "", choice: 1 });
  assert.deepEqual(last(), { ask: 1, kind: "input", value: "Overview", words: { title: "kind 1", prompt: "p", problem: "A doc needs a title" }, at: { value: "", choice: 1 } });
  const before = sent.length;
  d.receive({ answer: 1, value: { value: "", choice: 1 } });
  assert.equal(sent.length, before + 1, "the words again");
  d.receive({ answer: 1, value: { value: "Why", choice: 1 } });
  assert.deepEqual(await typed, { value: "Why", choice: 1 });
});

test("progress: a message that stays until it is done, shown again to a tab that comes; with no title, the thin line", async () => {
  const { d, sent, busy } = dialogs();
  let end = () => {};
  const run = d.progress("Checking tours…", () => new Promise<string>((resolve) => (end = () => resolve("done"))));
  d.close();
  d.reopen();
  assert.deepEqual(sent, [
    { ask: 1, kind: "progress", title: "Checking tours…" },
    { ask: 1, kind: "progress", title: "Checking tours…" },
  ]);
  end();
  assert.equal(await run, "done");
  assert.deepEqual(sent.at(-1), { ask: 1, kind: "done" });

  await Promise.all([d.progress(null, async () => assert.equal(d.isBusy(), true)), d.progress(null, async () => {})]);
  assert.deepEqual([busy, d.isBusy()], [[true, false], false]);
});

test("the rows of a list that a typed text leaves, with their headings", () => {
  const items = [{ label: "on x", heading: true }, { label: "Retry", detail: "why it waits" }, { label: "other", heading: true }, { label: "Save", description: "src/a.py" }];
  assert.deepEqual(filterRows(items, "", []), [0, 1, 2, 3]);
  assert.deepEqual(filterRows(items, "a.py", []), []);
  assert.deepEqual(filterRows(items, "A.PY", ["description"]), [2, 3]);
  assert.deepEqual(filterRows(items, "waits", ["detail"]), [0, 1]);
});
