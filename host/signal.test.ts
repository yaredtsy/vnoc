import assert from "node:assert/strict";
import { test } from "node:test";

import { Signal } from "./signal.ts";

test("the listeners hear an event in the order of `on`; a disposed one does not", () => {
  const signal = new Signal<number>();
  const heard: string[] = [];
  signal.on((v) => heard.push(`a${v}`));
  const b = signal.on((v) => heard.push(`b${v}`));
  signal.on((v) => heard.push(`c${v}`));
  signal.fire(1);
  b.dispose();
  b.dispose();
  signal.fire(2);
  assert.deepEqual(heard, ["a1", "b1", "c1", "a2", "c2"]);
});

test("a listener that throws is logged and the others still run", () => {
  const logged: unknown[] = [];
  const signal = new Signal<void>((e) => logged.push((e as Error).message));
  const heard: string[] = [];
  signal.on(() => {
    throw new Error("no");
  });
  signal.on(() => heard.push("b"));
  signal.fire();
  assert.deepEqual(heard, ["b"]);
  assert.deepEqual(logged, ["no"]);
});

test("an event fired inside a listener reaches a listener only after the event before it did", () => {
  const signal = new Signal<number>();
  const heard: string[] = [];
  signal.on((v) => {
    heard.push(`a${v}`);
    if (v === 1) {
      signal.fire(2);
      heard.push("a went on"); // the new event is delivered by the time `fire` returns
    }
  });
  signal.on((v) => heard.push(`b${v}`));
  signal.fire(1);
  signal.fire(3);
  assert.deepEqual(heard, ["a1", "b1", "a2", "b2", "a went on", "a3", "b3"]);
});

test("a listener added or disposed during a delivery: the added one waits for the next event, the disposed one is not called", () => {
  const signal = new Signal<number>();
  const heard: string[] = [];
  let added = false;
  let second: { dispose(): void };
  signal.on((v) => {
    heard.push(`a${v}`);
    second.dispose();
    if (!added) signal.on((w) => heard.push(`late${w}`));
    added = true;
  });
  second = signal.on((v) => heard.push(`b${v}`));
  signal.fire(1);
  signal.fire(2);
  assert.deepEqual(heard, ["a1", "a2", "late2"]);
});
