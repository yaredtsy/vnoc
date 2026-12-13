import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskAsk, TaskButton } from "@vnoc/shared/tasks.ts";

import { type Level, TaskActions, type TaskActionDeps, firstLine } from "./taskActions.ts";

// What a click does in the host, with no VS Code: the button's own ask comes first, Escape sends nothing, the core's answer is said as it came.

function host(answers: { input?: (string | undefined)[]; pick?: (string[] | undefined)[]; say?: (string | undefined)[]; reply?: unknown } = {}) {
  const sent: { method: string; params: object }[] = [];
  const said: { level: Level; text: string; buttons: string[] }[] = [];
  const inputs: { title: string; prompt: string }[] = [];
  const selected: string[] = [];
  const deps: TaskActionDeps = {
    request: async (method, params) => {
      sent.push({ method, params });
      if (answers.reply instanceof Error) throw answers.reply;
      return answers.reply ?? { ok: true, text: "done: it\n  more words", refusals: [] };
    },
    say: async (level, text, buttons) => (said.push({ level, text, buttons }), answers.say?.shift()),
    input: async (options) => (inputs.push(options), answers.input?.shift()),
    pick: async () => answers.pick?.shift(),
    select: (id) => void selected.push(id),
  };
  return { actions: new TaskActions(deps), sent, said, inputs, selected };
}

const button = (verb: string, ask: TaskAsk | null = null): TaskButton => ({ verb, label: verb, primary: false, ask });

test("a button with no ask sends its verb at once, and the command's first line is said", async () => {
  const h = host();
  await h.actions.act("ab12", button("approve"));
  assert.deepEqual(h.sent, [{ method: "vnoc/tasksDo", params: { verb: "approve", id: "ab12" } }]);
  assert.deepEqual(h.said, [{ level: "info", text: "done: it", buttons: [] }]);
});

test("a line is asked in the input box, and sent with the verb; Escape sends nothing", async () => {
  const ask: TaskAsk = { kind: "line", title: "Send back 2 Follow users", prompt: "What should change?" };
  const h = host({ input: ["only the posts one follows", undefined] });
  await h.actions.act("ab12", button("send-back", ask));
  assert.deepEqual(h.inputs, [{ title: "Send back 2 Follow users", prompt: "What should change?" }]);
  assert.deepEqual(h.sent[0].params, { verb: "send-back", id: "ab12", line: "only the posts one follows" });
  await h.actions.act("ab12", button("send-back", ask));
  assert.equal(h.sent.length, 1, "Escape: nothing was sent");
  assert.equal(h.said.length, 1, "and nothing was said");
});

test("a pick is sent as `without`; Escape sends nothing, and picking none is sent as an empty list", async () => {
  const ask: TaskAsk = { kind: "pick", title: "t", prompt: "p", choices: [{ id: "c1", label: "1.1 Store likes" }, { id: "c2", label: "1.2 Show them" }] };
  const h = host({ pick: [["c2"], undefined, []] });
  await h.actions.act("ab12", button("approve-without", ask));
  assert.deepEqual(h.sent[0].params, { verb: "approve-without", id: "ab12", without: ["c2"] });
  await h.actions.act("ab12", button("approve-without", ask));
  assert.equal(h.sent.length, 1);
  await h.actions.act("ab12", button("approve-without", ask));
  assert.deepEqual(h.sent[1].params, { verb: "approve-without", id: "ab12", without: [] });
});

test("a delete asks once: only its own yes sends it", async () => {
  const ask: TaskAsk = { kind: "confirm", text: "Delete Add likes and its 11 tasks? It goes to the trash.", yes: "Delete" };
  // the answers are in the order of what is said: the question, the sentence of what happened (nothing to click), the question again
  const h = host({ say: ["Delete", undefined, undefined] });
  await h.actions.act("ab12", button("delete", ask));
  assert.deepEqual(h.said[0], { level: "warn", text: ask.text, buttons: ["Delete"] });
  assert.equal(h.sent.length, 1);
  await h.actions.act("ab12", button("delete", ask));
  assert.equal(h.sent.length, 1, "dismissed: nothing was sent");
});

test("a refusal is said whole, as an error, with every reason", async () => {
  const text = "refused: 2 reasons. Nothing was written\n  1. a\n  2. b";
  const h = host({ input: ["not wanted"], reply: { ok: false, text, refusals: [] } });
  await h.actions.act("ab12", button("drop", { kind: "line", prompt: "why" }));
  assert.deepEqual(h.said, [{ level: "error", text, buttons: [] }]);
});

test("a core that cannot be reached is said, not thrown", async () => {
  const h = host({ reply: new Error("the core is not running") });
  await h.actions.act("ab12", button("approve"));
  assert.equal(h.said[0].level, "error");
  assert.match(h.said[0].text, /not running/);
});

test("look selects the task and asks nothing of the core", async () => {
  const h = host();
  await h.actions.act("ab12", button("look"));
  assert.deepEqual(h.selected, ["ab12"]);
  assert.equal(h.sent.length, 0);
});

test("the first line of an answer is the sentence of what happened", () => {
  assert.equal(firstLine("approved: A (k1) · 4 tasks are todo\n  see it"), "approved: A (k1) · 4 tasks are todo");
});
