import assert from "node:assert/strict";
import { test } from "node:test";

import { CallScheduler } from "@vnoc/shared/callScheduler.ts";
import { TrustNotice } from "./trustNotice.ts";

/** The notice as `CallTrees` wires it to the scheduler, in front of a core that refuses every tree for trust. */
function window_() {
  const notice = new TrustNotice();
  const timers: (() => void)[] = [];
  let shown = 0;
  let asked = 0;
  const states = new Map<string, string>();
  const scheduler = new CallScheduler({
    clock: { setTimeout: (fn) => timers.push(fn) - 1, clearTimeout: (handle) => void (timers[handle as number] = () => {}) },
    fetch: async (key) => {
      const click = notice.starts(key);
      asked++;
      await null;
      if (notice.refused(click)) shown++;
      throw new Error("this folder is not trusted");
    },
    probe: () => Promise.reject(new Error("this folder is not trusted")),
    onTree: () => {},
    onState: (key, state, message) => void states.set(key, state === "failed" ? `failed: ${message}` : state),
    onProbe: () => {},
    onProbeDropped: () => {},
    onDropped: () => {},
    onReset: () => {},
  });
  let revision = 0;
  let open: string[] = [];
  const settle = () => new Promise((resolve) => setImmediate(resolve));
  const want = async (keys: string[], byPerson: boolean) => {
    open = keys;
    notice.want(keys, byPerson);
    scheduler.setWanted(keys.map((key) => ({ key, reason: "open" as const })));
    await settle();
  };
  return {
    /** a click that opens these cards beside what is open */
    click: (...keys: string[]) => want([...open, ...keys], true),
    close: (key: string) => want(open.filter((k) => k !== key), true),
    /** the window opens with these cards open: nobody clicked */
    restore: (...keys: string[]) => want(keys, false),
    /** a saved file: the index moves, and after the debounce the failed keys that are wanted are asked again */
    edit: async () => {
      scheduler.indexChanged(++revision);
      timers.splice(0).forEach((fn) => fn());
      await settle();
    },
    retry: async (key: string) => {
      notice.retry(key);
      scheduler.retry(key);
      await settle();
    },
    restart: async () => {
      notice.restarted();
      scheduler.restarted();
      await settle();
    },
    shown: () => shown,
    asked: () => asked,
    state: (key: string) => states.get(key),
  };
}

test("two open cards and three edits: every edit asks again, and the window has said it once", async () => {
  const w = window_();
  await w.restore("a.rs::one", "a.rs::two");
  assert.deepEqual([w.asked(), w.shown()], [2, 1]);
  for (const asked of [4, 6, 8]) {
    await w.edit();
    assert.deepEqual([w.asked(), w.shown()], [asked, 1]);
  }
  assert.equal(w.state("a.rs::one"), "failed: this folder is not trusted", "the card still says why it has no tree");
});

test("a person's click or Retry is answered again, once; an edit after it is not", async () => {
  const w = window_();
  await w.click("a.rs::one");
  assert.equal(w.shown(), 1);
  await w.click("a.rs::two");
  assert.equal(w.shown(), 2);
  await w.edit();
  assert.equal(w.shown(), 2);
  await w.retry("a.rs::one");
  assert.equal(w.shown(), 3);
  await w.close("a.rs::two");
  await w.edit();
  assert.equal(w.shown(), 3);
});

test("one click that opens several cards is answered once, also when some wait for a place", async () => {
  const w = window_();
  await w.click("a.rs::one", "a.rs::two", "a.rs::three");
  assert.deepEqual([w.asked(), w.shown()], [3, 1]);
});

test("a core started again says it again", async () => {
  const w = window_();
  await w.restore("a.rs::one");
  await w.restart();
  assert.equal(w.shown(), 2);
});
