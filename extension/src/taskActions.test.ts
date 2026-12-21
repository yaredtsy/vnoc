import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskAsk, TaskButton, TaskPageRef, TaskRow } from "@vnoc/shared/tasks.ts";

import { type Level, TaskActions, type TaskActionDeps, firstLine, insideRepo } from "./taskActions.ts";

// What a click does in the host, with no VS Code: the button's own ask comes first, Escape sends nothing, the core's answer is said as it came.

function host(answers: { input?: (string | undefined)[]; pick?: (string[] | undefined)[]; say?: (string | undefined)[]; reply?: unknown; choose?: (string | undefined)[]; node?: (string | undefined)[]; rows?: TaskRow[]; trash?: unknown; files?: { kind: string; at: string; text: string; from: unknown }[]; line?: string; repo?: Record<string, string> } = {}) {
  const sent: { method: string; params?: object }[] = [];
  const chosen: { id: string; label: string }[][] = [];
  const opened: string[] = [];
  const pages: { ref: TaskPageRef; title: string }[] = [];
  const briefs: string[] = [];
  const said: { level: Level; text: string; buttons: string[] }[] = [];
  const inputs: { title: string; prompt: string }[] = [];
  const selected: string[] = [];
  const deps: TaskActionDeps = {
    request: async (method, params) => {
      sent.push({ method, params });
      if (answers.reply instanceof Error) throw answers.reply;
      if (method === "vnoc/tasksTrash") return answers.trash;
      if (method === "vnoc/task") return { store: true, message: null, task: { row: { line: answers.line ?? "Add likes" }, sections: { documents: { docs: answers.files ?? [] } }, agent_brief: " 1.1.2  + save_like\n WRITE  + blog/x.py::f\n" } };
      return answers.reply ?? { ok: true, text: "done: it\n  more words", refusals: [] };
    },
    rows: async () => answers.rows ?? [],
    choose: async (items) => (chosen.push(items), answers.choose?.shift()),
    node: async () => answers.node?.shift(),
    openDoc: (id, name) => void opened.push(`${id}/${name}`),
    openBrief: (id) => void briefs.push(id),
    openPage: (ref, title) => void pages.push({ ref, title }),
    repoText: async (file) => answers.repo?.[file] ?? null,
    say: async (level, text, buttons) => (said.push({ level, text, buttons }), answers.say?.shift()),
    input: async (options) => (inputs.push(options), answers.input?.shift()),
    pick: async () => answers.pick?.shift(),
    select: (id) => void selected.push(id),
  };
  return { actions: new TaskActions(deps), sent, said, inputs, selected, chosen, opened, briefs, pages };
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

// ------------------------------------------------------------------------------------------------------------------ making and changing a task (TK24a)

const row = (id: string, number: string, line: string, add: boolean, depth = 0): TaskRow =>
  ({ id, number, line, depth, allows: { add, title: true, description: true, why: false, assigned: true, no_code: true, documents: true, moves: true } }) as TaskRow;

test("a part is added by two answers: a part, and its title", async () => {
  const h = host({ choose: ["part"], input: ["Rate limits"] });
  await h.actions.add("p1");
  assert.deepEqual(h.sent, [{ method: "vnoc/tasksDo", params: { verb: "add", id: "p1", title: "Rate limits" } }]);
});

test("a leaf that changes is added by four answers: a leaf, the role, the node searched by name, and its description", async () => {
  const h = host({ choose: ["leaf", "changes"], node: ["blog/feed.py::rank_posts"], input: ["rank by the count of likes"] });
  await h.actions.add("p1");
  assert.deepEqual(h.sent, [{ method: "vnoc/tasksDo", params: { verb: "add", id: "p1", role: "changes", node: "blog/feed.py::rank_posts", description: "rank by the count of likes" } }]);
  assert.deepEqual(h.chosen[1].map((c) => c.id), ["creates", "changes", "adds", "removes"]);
});

test("a leaf that creates is typed, and says what it makes", async () => {
  const h = host({ choose: ["leaf", "creates", "function"], input: ["blog/store/likes.py::unlike", "undo a like"] });
  await h.actions.add("p1");
  assert.deepEqual(h.sent[0].params, { verb: "add", id: "p1", role: "creates", node: "blog/store/likes.py::unlike", node_kind: "function", description: "undo a like" });
});

test("Escape at any question sends nothing and says nothing", async () => {
  // at the first, at the role, at the node, at the description
  for (const [choose, node, input] of [[[undefined], [], []], [["leaf", undefined], [], []], [["leaf", "adds"], [undefined], []], [["leaf", "adds"], ["a.py::f"], [undefined]]] as const) {
    const h = host({ choose: [...choose], node: [...node], input: [...input] });
    await h.actions.add("p1");
    assert.equal(h.sent.length, 0);
    assert.equal(h.said.length, 0);
  }
});

test("a refused add says every reason, as the core gave them", async () => {
  const text = "refused: 1 reason. Nothing was written\n  1. new: the description of `creates` is missing";
  const h = host({ choose: ["part"], input: ["x"], reply: { ok: false, text, refusals: [] } });
  await h.actions.add("p1");
  assert.deepEqual(h.said, [{ level: "error", text, buttons: [] }]);
});

test("an edit in place is the core's edit: a description is the task's, and the why of a read names its touch", async () => {
  const h = host();
  await h.actions.edit("ab12", "title", "Show the counts");
  await h.actions.edit("ab12", "description", "the counts a page shows");
  await h.actions.edit("ab12", "why", "a new why of the node", "a.py::f");
  assert.deepEqual(h.sent.map((s) => s.params), [
    { verb: "edit", id: "ab12", title: "Show the counts" },
    { verb: "edit", id: "ab12", description: "the counts a page shows" },
    { verb: "edit", id: "ab12", why: "a new why of the node", touch: "a.py::f" },
  ]);
});

test("a document opens in an editor tab, whatever its name; its text is the core's, and saving it sends the whole text with the file's name; a refusal fails the save with its reason", async () => {
  const h = host({ files: [{ kind: "file", at: "spec.md", text: "The spec.\n", from: null }, { kind: "file", at: "rules.md", text: "from above\n", from: { id: "m0a1" } }] });
  h.actions.editDoc("ab12", "spec.md");
  assert.deepEqual(h.opened, ["ab12/spec.md"]);
  assert.equal(await h.actions.readDoc("ab12", "spec.md"), "The spec.\n");
  assert.equal(await h.actions.readDoc("ab12", "rules.md"), "", "a file of a task above is not this task's to edit: its tab is empty");
  assert.equal(await h.actions.readDoc("ab12", "notes.md"), "", "a file that is not written yet: an empty tab");
  await h.actions.saveDoc("ab12", "spec.md", "New words.\n");
  assert.deepEqual(h.sent.at(-1), { method: "vnoc/tasksDo", params: { verb: "edit", id: "ab12", doc: "spec.md", text: "New words.\n" } });
  await h.actions.saveDoc("ab12", "plan.md", "");
  assert.deepEqual(h.sent.at(-1), { method: "vnoc/tasksDo", params: { verb: "edit", id: "ab12", doc: "plan.md", text: "" } });
  const refused = host({ reply: { ok: false, text: "refused: 1 reason\n  1. no", refusals: [] } });
  await assert.rejects(refused.actions.saveDoc("ab12", "x.md", "x"), /refused: 1 reason/);
  assert.equal(refused.said[0].level, "error");
});

test("+ document asks a name, the core makes the empty file, and its tab opens; a name the task has is only opened, never blanked; a refusal opens nothing; Escape sends nothing", async () => {
  const h = host({ input: ["notes.md"] });
  await h.actions.addDoc("ab12");
  assert.deepEqual(h.inputs[0].title, "New document");
  assert.deepEqual(h.sent.at(-1), { method: "vnoc/tasksDo", params: { verb: "edit", id: "ab12", doc: "notes.md", text: "" } });
  assert.deepEqual(h.opened, ["ab12/notes.md"]);
  const has = host({ input: ["spec.md"], files: [{ kind: "file", at: "spec.md", text: "kept\n", from: null }] });
  await has.actions.addDoc("ab12");
  assert.ok(!has.sent.some((s) => (s.params as { text?: string })?.text === ""), "it is not written over");
  assert.deepEqual(has.opened, ["ab12/spec.md"]);
  const refused = host({ input: ["../x.md"], reply: { ok: false, text: "refused: 1 reason\n  1. no folder in it", refusals: [] } });
  await refused.actions.addDoc("ab12");
  assert.deepEqual(refused.opened, []);
  assert.equal(refused.said[0].level, "error");
  const escaped = host({ input: [undefined] });
  await escaped.actions.addDoc("ab12");
  assert.deepEqual(escaped.sent, []);
});

test("a drop is the core's move, with the place it says", async () => {
  const h = host();
  await h.actions.move("t3", { before: "t2" });
  assert.deepEqual(h.sent, [{ method: "vnoc/tasksDo", params: { verb: "move", id: "t3", before: "t2" } }]);
});

test("Move to… picks the row, then the place; under it is offered only where the core says the row takes a child", async () => {
  const rows = [row("u1", "1", "Add likes", true), row("t1", "1.1", "Store likes", true, 1), row("t2", "1.1.1", "Like", false, 2), row("self", "1.1.2", "save_like", false, 2)];
  const h = host({ rows, choose: ["t2", "before"] });
  await h.actions.moveTo("self");
  assert.deepEqual(h.chosen[0].map((c) => c.id), ["u1", "t1", "t2"], "the task itself is not a place to go");
  assert.deepEqual(h.chosen[1].map((c) => c.id), ["after", "before"], "a leaf takes no child");
  assert.deepEqual(h.sent[0].params, { verb: "move", id: "self", before: "t2" });
  const part = host({ rows, choose: ["t1", "under"] });
  await part.actions.moveTo("self");
  assert.deepEqual(part.chosen[1].map((c) => c.id), ["after", "before", "under"]);
  assert.deepEqual(part.sent[0].params, { verb: "move", id: "self", under: "t1" });
  const escaped = host({ rows, choose: ["t1", undefined] });
  await escaped.actions.moveTo("self");
  assert.equal(escaped.sent.length, 0);
});

test("a deleted plan is restored from a pick of the trash, as the core listed it; an empty trash is said", async () => {
  const trash = { store: true, message: null, rows: [{ entry: "20261213T174718_2ff3", id: "2ff3", line: "Follow users", tasks: 4, at: "", when: "2026-12-13 17:47", ago: "3 min" }] };
  const h = host({ trash, choose: ["20261213T174718_2ff3"] });
  await h.actions.restore();
  assert.deepEqual(h.chosen[0], [{ id: "20261213T174718_2ff3", label: "Follow users", description: "4 tasks", detail: "deleted 2026-12-13 17:47 · 3 min ago" }]);
  assert.deepEqual(h.sent.at(-1), { method: "vnoc/tasksDo", params: { verb: "restore", id: "20261213T174718_2ff3" } });
  const none = host({ trash: { store: true, message: "the trash is empty", rows: [] } });
  await none.actions.restore();
  assert.deepEqual(none.said, [{ level: "info", text: "the trash is empty", buttons: [] }]);
  assert.equal(none.sent.length, 1, "only the read of the trash was asked");
});

test("*As the agent reads it* opens the brief's tab, and its text is the core's, read each time", async () => {
  const h = host();
  h.actions.openBrief("ab12");
  assert.deepEqual(h.briefs, ["ab12"]);
  assert.equal(await h.actions.readBrief("ab12"), " 1.1.2  + save_like\n WRITE  + blog/x.py::f\n");
  await h.actions.readBrief("ab12");
  assert.deepEqual(h.sent.map((s) => s.method), ["vnoc/task", "vnoc/task"], "each read asks the core: what is open is never the old text");
});

const partRow = (id: string, number: string, depth: number, kind: TaskRow["kind"], add: boolean): TaskRow =>
  ({ id, number, parent: null, depth, kind, mark: "◇", state: "proposed", role: null, line: id, description: null, description_from: null, kind_icon: null, right: null, done: null, all: null, dropped: 0, has_children: true, node: null, bar: [], chips: [], held_by: null, allows: { add, title: true, description: true, why: false, assigned: true, no_code: true, documents: true, moves: true } }) as TaskRow;

test("New Task Here asks an idea or a leaf first; an idea is a draft about the node, sent with no task for the core to find the top one; Escape sends nothing", async () => {
  const h = host({ choose: ["idea", undefined], input: ["Cache the feed", "x"] });
  await h.actions.newHere("blog/feed.py::build_feed");
  assert.deepEqual(h.chosen[0].map((c) => c.id), ["idea", "leaf"]);
  assert.deepEqual(h.sent, [{ method: "vnoc/tasksDo", params: { verb: "add", id: "", title: "Cache the feed", about: "blog/feed.py::build_feed" } }]);
  await h.actions.newHere("blog/feed.py::build_feed");
  assert.equal(h.sent.length, 1, "Escape at the first question sends nothing");
});

test("New Task Here, a leaf: the part is asked (only a part that takes a child), then what it does to the node; the node is the one it was chosen on", async () => {
  const rows = [partRow("u1", "1", 0, "parent", true), partRow("p1", "1.1", 1, "parent", true), partRow("l1", "1.1.1", 2, "leaf", false)];
  const h = host({ rows, choose: ["leaf", "p1", "changes"], input: ["rank by likes"] });
  await h.actions.newHere("blog/feed.py::rank_posts");
  assert.deepEqual(h.chosen[1].map((c) => c.id), ["u1", "p1"], "a leaf takes none");
  assert.deepEqual(h.sent[0].params, { verb: "add", id: "p1", role: "changes", node: "blog/feed.py::rank_posts", description: "rank by likes" });
});

test("New Task Here, a leaf that creates: the node is typed, starting from the node it was chosen on, and what it makes is asked", async () => {
  const h = host({ rows: [partRow("p1", "1.1", 1, "parent", true)], choose: ["leaf", "p1", "creates", "function"], input: ["blog/store/likes.py::drop_like", "remove a like"] });
  await h.actions.newHere("blog/store/likes.py");
  assert.equal((h.inputs[0] as { value?: string }).value, "blog/store/likes.py");
  assert.deepEqual(h.sent[0].params, { verb: "add", id: "p1", role: "creates", node: "blog/store/likes.py::drop_like", node_kind: "function", description: "remove a like" });
});

test("New Task Here, a leaf, with no part to put it under: says so and sends nothing", async () => {
  const h = host({ rows: [], choose: ["leaf"] });
  await h.actions.newHere("blog/feed.py");
  assert.equal(h.sent.length, 0);
  assert.match(h.said[0].text, /No part of a plan takes a leaf/);
});

test("an idea is one line in the input box, added as a draft under the top task; Escape and an empty line send nothing", async () => {
  const h = host({ input: ["  Comments can be edited ", undefined, "   "] });
  await h.actions.addIdea("top1");
  assert.deepEqual(h.inputs, [{ title: "Add an idea", prompt: "The idea, one line" }]);
  assert.deepEqual(h.sent, [{ method: "vnoc/tasksDo", params: { verb: "add", id: "top1", title: "Comments can be edited" } }]);
  await h.actions.addIdea("top1");
  await h.actions.addIdea("top1");
  assert.equal(h.sent.length, 1, "Escape and a blank line: nothing was sent");
});

test("Open on a page for people names its tab by the file and the task's line, and the tab reads the page as the core's panel has it; a page that is gone has no text", async () => {
  const page = "<p>the path of a like</p>";
  const h = host({ files: [{ kind: "file", at: "likes-flow.html", text: page, from: null }, { kind: "file", at: "map.html", text: "<p>from above</p>", from: { id: "m0a1" } }] });
  await h.actions.openPage({ id: "k1a0", file: "likes-flow.html" });
  assert.deepEqual(h.pages, [{ ref: { id: "k1a0", file: "likes-flow.html" }, title: "likes-flow.html · Add likes" }]);
  assert.deepEqual(await h.actions.readPage({ id: "k1a0", file: "likes-flow.html" }), { title: "likes-flow.html · Add likes", text: page });
  // a page of a task above is read from that task's own panel: only the files that are its own are the answer
  assert.equal((await h.actions.readPage({ id: "k1a0", file: "map.html" })).text, null, "from above: this panel does not have it as its own");
  assert.equal((await h.actions.readPage({ id: "k1a0", file: "gone.html" })).text, null);
});

test("a page that is a file of the repository is read as the editor has it, and its title is its file name and the task's line; one outside the repository has no text", async () => {
  const h = host({ repo: { "docs/flow/store.html": "<p>store</p>" }, line: "Store likes" });
  await h.actions.openPage({ id: "k1b0", path: "docs/flow/store.html" });
  assert.deepEqual(h.pages, [{ ref: { id: "k1b0", path: "docs/flow/store.html" }, title: "store.html · Store likes" }]);
  assert.deepEqual(await h.actions.readPage({ id: "k1b0", path: "docs/flow/store.html" }), { title: "store.html · Store likes", text: "<p>store</p>" });
  assert.equal((await h.actions.readPage({ id: "k1b0", path: "../outside.html" })).text, null);
  // a task with no line says only the file's name
  const bare = host({ repo: { "a.html": "x" }, line: "" });
  assert.equal((await bare.actions.readPage({ id: "k1b0", path: "a.html" })).title, "a.html");
});

test("a page of the repository is read only from inside it: a path out of it, or an absolute one, is none", () => {
  const root = "/work/miniblog";
  assert.equal(insideRepo(root, "docs/flow/store.html"), "/work/miniblog/docs/flow/store.html");
  assert.equal(insideRepo(root, "docs/../flow.html"), "/work/miniblog/flow.html");
  for (const out of ["../outside.html", "docs/../../outside.html", "/etc/passwd.html", "/work/miniblog-other/a.html"]) assert.equal(insideRepo(root, out), null, out);
});

test("a change from the viewer is the core's own edit --doc: marked, placed, or taken away; the delete asks first and dismissed sends nothing", async () => {
  const h = host();
  await h.actions.doc("ab12", "spec.md", { always: true });
  await h.actions.doc("ab12", "spec.md", { at: 1 });
  assert.deepEqual(
    h.sent.map((s) => s.params),
    [
      { verb: "edit", id: "ab12", doc: "spec.md", always: true },
      { verb: "edit", id: "ab12", doc: "spec.md", at: 1 },
    ],
  );
  assert.deepEqual(h.said.map((s) => s.level), ["info", "info"], "what came back is said");
  // 🗑: a message with one button; dismissed, nothing is sent
  const asked = host({ say: [undefined] });
  await asked.actions.doc("ab12", "spec.md", { remove: true });
  assert.deepEqual(asked.said, [{ level: "warn", text: "Delete spec.md? Its file is taken away from the task.", buttons: ["Delete spec.md"] }]);
  assert.deepEqual(asked.sent, []);
  // the button: it is sent, by you
  const yes = host({ say: ["Delete spec.md"] });
  await yes.actions.doc("ab12", "spec.md", { remove: true });
  assert.deepEqual(yes.sent.map((s) => s.params), [{ verb: "edit", id: "ab12", doc: "spec.md", remove: true }]);
  // a refusal of the core (a place that does not fit) is said as an error
  const refused = host({ reply: { ok: false, text: "refused: 1 reason\n  1. the task has 3 documents of its own", refusals: [] } });
  await refused.actions.doc("ab12", "spec.md", { at: 9 });
  assert.equal(refused.said[0].level, "error");
});
