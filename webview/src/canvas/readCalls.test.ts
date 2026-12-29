// The whole way of the chevron of a language that loads its project first (docs/43 §4.3 point 6): nothing is asked for by itself; the click is an
// intent, the session opens the card, the host wants its tree, and the scheduler asks for it (the host's `fetch` is `vnoc/callTree`).

import assert from "node:assert/strict";
import { test } from "node:test";

import { CallScheduler } from "@vnoc/shared/callScheduler.ts";
import { callsOf, wantedCalls } from "@vnoc/shared/calls.ts";
import { loadsFirst } from "@vnoc/shared/languages.ts";
import type { CallTreeResult, Kind, TreeNode } from "@vnoc/shared/messages.ts";
import { type Intent, MAIN, type Session, emptySession, openOf, reduce } from "@vnoc/shared/session.ts";
import { canvasKey } from "./keys.ts";
import { layout } from "./layout.ts";

const def = (id: string, kind: Kind, name: string, children: TreeNode[] = []): TreeNode => ({ id, kind, name, path: id.split("::")[0], qualname: null, range: null, syntax_error: false, node_id: null, docs: 0, link: null, children });
const tree = def("/", "folder", "repo", [def("a.rs", "file", "a.rs", [def("a.rs::top", "function", "top")])]);
const loading = { ".rs": "Rust" };

test("a card of a language that loads first: looking asks for no tree, the chevron asks for one", async () => {
  const fetched: string[] = [];
  const probed: string[] = [];
  let answer: (result: CallTreeResult) => void = () => {};
  const scheduler = new CallScheduler({
    clock: { setTimeout: () => 0, clearTimeout: () => {} },
    fetch: (key) => new Promise((resolve) => (fetched.push(key), (answer = resolve))),
    probe: (key) => (probed.push(key), Promise.reject(new Error("the project is not loaded"))),
    loadsFirst: (key) => loadsFirst(loading, key),
    onProbe: () => {},
    onProbeDropped: () => {},
    onTree: () => {},
    onState: () => {},
    onDropped: () => {},
    onReset: () => {},
  });
  let session: Session = emptySession();
  const act = (intent: Intent) => {
    session = reduce(session, MAIN, intent, tree, () => undefined);
  };
  /** what `CallTrees.update` does after every change of the session */
  const want = () => scheduler.setWanted(wantedCalls(session, tree, scheduler.all(), (key) => loadsFirst(loading, key) !== null), ["a.rs::top"]);
  const card = () => {
    const calls = (id: string) => callsOf({ trees: scheduler.all() }, id);
    const laid = layout(tree, new Set(openOf(session.contexts[MAIN])), new Set(), calls, new Set(), tree, undefined, undefined, (path) => loadsFirst(loading, path));
    return { laid, card: laid.nodes.find((p) => p.id === "a.rs::top")! };
  };

  act({ type: "expand", ids: ["a.rs"] });
  act({ type: "select", id: "a.rs::top" });
  want();
  assert.deepEqual(fetched, [], "selected and on screen: no prefetch");
  assert.deepEqual(probed, ["a.rs::top"], "the probe, which the core sends as `background`");
  assert.equal(card().card.callsChevron, true);

  // the click: what the chevron, Space and → all do
  const intent = canvasKey(" ", card().laid, tree, "a.rs::top");
  assert.deepEqual(intent, { type: "toggle", id: "a.rs::top" });
  act(intent!);
  want();
  assert.deepEqual(fetched, ["a.rs::top"]);

  const leaf = { key: null, name: "leaf", qualname: "leaf", path: null, kind: "function" as const, call_count: 1, call_sites: [], marks: [], children: [] };
  answer({ revision: 1, root: { key: "a.rs::top", name: "top", qualname: "top", path: "a.rs", kind: "function", call_count: 1, call_sites: [], marks: [], children: [leaf] } });
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(card().laid.nodes.some((p) => p.role === "call" && p.name === "leaf"), true);
});
