import * as path from "node:path";

import type { TaskAsk, TaskButton, TaskDoAnswer, TaskDocChange, TaskPageRef, TaskRow, TasksDoParams, TasksTrash } from "@vnoc/shared/tasks.ts";

// What a click on a button of a task does in the host (docs/29-tasks/build/05 TK24), and what making and changing a task does (TK24a). The button, with what it asks first, is the core's (`vnoc/task`,
// `vnoc/tasksTurn`): this file asks it in VS Code's own input box (one line, Enter sends, Escape cancels), a pick or one yes, sends the verb to the core (`vnoc/tasksDo`, by you) and says what came back.
// An edit is asked here one question at a time (the quick pick of §6), and sent as the core's own `add`, `edit`, `move` and `restore`. It decides nothing about a task (P1): which edits a task
// allows, its numbers after a move and every refusal are the core's, and what is said is the answer it gave. No `vscode` in it: what the host gives it is in `TaskActionDeps`.

export type Level = "info" | "warn" | "error";

/** One thing a single pick offers. */
export interface Choice {
  id: string;
  label: string;
  description?: string;
  detail?: string;
}

export interface TaskActionDeps {
  /** a request to the core */
  request(method: "vnoc/tasksDo" | "vnoc/tasksTrash" | "vnoc/task", params?: object): Promise<unknown>;
  /** the rows of the tree, as the core made them: what *Move to…* lists */
  rows(): Promise<TaskRow[]>;
  /** a pick of one of these (the quick pick, one question at a time); undefined: Escape */
  choose(items: Choice[], options: { title: string; prompt: string }): Promise<string | undefined>;
  /** a node of the code, searched by name; its address, or undefined: Escape */
  node(options: { title: string; prompt: string }): Promise<string | undefined>;
  /** one of a task's documents opens in an editor tab */
  openDoc(id: string, name: string): void;
  /** the brief the agent reads opens in a read-only editor tab, read again from the core */
  openBrief(id: string): void;
  /** a page for people opens in an editor tab of its own, with this title; one tab for each page */
  openPage(ref: TaskPageRef, title: string): void;
  /** a file of the repository, as the editor has it (unsaved typing shows): null when there is none, or when it is not inside the repository */
  repoText(path: string): Promise<string | null>;
  /** a message, with the buttons it offers; the answer is the button clicked, or undefined when it was dismissed */
  say(level: Level, text: string, buttons: string[]): Promise<string | undefined>;
  /** one line in the input box at the top of the window; undefined: Escape */
  input(options: { title: string; prompt: string; value?: string }): Promise<string | undefined>;
  /** some of the choices, picked in a list; undefined: Escape */
  pick(items: { id: string; label: string }[], options: { title: string; prompt: string }): Promise<string[] | undefined>;
  /** the task's panel opens: what `look` does */
  select(id: string): void;
}

/** Where a page that is a file of the repository is, from the repository's root: none when it points outside the repository (`../x.html`, an absolute path), so that a task file that came by `git pull` reads nothing else. */
export function insideRepo(root: string, file: string): string | null {
  const target = path.resolve(root, file);
  return target.startsWith(root + path.sep) ? target : null;
}

/** The first line of the command's answer: *approved: Add likes (k1a0) · 4 tasks are todo*. The rest of it (what to do next) is for the terminal. */
export const firstLine = (text: string): string => text.split("\n", 1)[0];

export class TaskActions {
  private readonly deps: TaskActionDeps;

  constructor(deps: TaskActionDeps) {
    this.deps = deps;
  }

  /** One click. A button that asks is asked first: Escape stops it with nothing sent. The answer is shown as a message: the command's first line, or every reason it was refused. */
  async act(id: string, button: TaskButton): Promise<void> {
    if (button.verb === "look") return this.deps.select(id);
    const params: TasksDoParams = { verb: button.verb, id };
    const ask: TaskAsk | null = button.ask;
    if (ask?.kind === "line") {
      const line = await this.deps.input({ title: ask.title ?? button.label, prompt: ask.prompt ?? "" });
      if (line === undefined) return;
      params.line = line;
    } else if (ask?.kind === "pick") {
      const picked = await this.deps.pick(ask.choices ?? [], { title: ask.title ?? button.label, prompt: ask.prompt ?? "" });
      if (picked === undefined) return;
      params.without = picked;
    } else if (ask?.kind === "confirm") {
      const yes = ask.yes ?? button.label;
      if ((await this.deps.say("warn", ask.text ?? "", [yes])) !== yes) return;
    }
    await this.send(params, button.label);
  }

  /** Sends one verb to the core and says what came back: the command's first line, or every reason it was refused. Gives whether it worked. */
  private async send(params: TasksDoParams, what: string): Promise<boolean> {
    let answer: TaskDoAnswer;
    try {
      answer = (await this.deps.request("vnoc/tasksDo", params)) as TaskDoAnswer;
    } catch (e) {
      await this.deps.say("error", `${what} did not reach the core: ${String((e as Error).message ?? e)}`, []);
      return false;
    }
    if (answer.ok) await this.deps.say("info", firstLine(answer.text), []);
    else await this.deps.say("error", answer.text, []);
    return answer.ok;
  }

  /** *+ Add an idea…* on the Backlog (`screens/02` §5.5): one line, and a draft is added under the top task, at the bottom of NEXT. Escape cancels; nothing is written before the line. */
  async addIdea(owner: string): Promise<void> {
    const title = await this.deps.input({ title: "Add an idea", prompt: "The idea, one line" });
    if (title === undefined || title.trim() === "") return;
    await this.send({ verb: "add", id: owner, title: title.trim() }, "Add");
  }

  /**
   * `+` on a row: a task is added under it, one question at a time (`build/01` §6, TK24a): a part or a leaf · for a leaf, what it does to its node · the node (for `changes`, `adds` and `removes` picked from the code
   * by name; for `creates` typed, and what it makes) · its description, or for a part the title. Escape cancels at any step, and nothing is written before the last answer.
   */
  async add(parent: string): Promise<void> {
    const d = this.deps;
    const what = await d.choose(
      [
        { id: "part", label: "A part", description: "a title; the leaves come under it" },
        { id: "leaf", label: "A leaf", description: "one write on one node" },
      ],
      { title: "Add a task", prompt: "A part or a leaf?" },
    );
    if (what === undefined) return;
    if (what === "part") {
      const title = await d.input({ title: "Add a part", prompt: "Its title" });
      if (title === undefined) return;
      await this.send({ verb: "add", id: parent, title }, "Add");
      return;
    }
    const role = await d.choose(
      ROLES.map(([id, label, description]) => ({ id, label, description })),
      { title: "Add a leaf", prompt: "What does it do to its node?" },
    );
    if (role === undefined) return;
    let node: string | undefined;
    let nodeKind: string | undefined;
    if (role === "creates") {
      node = await d.input({ title: "Add a leaf that creates", prompt: "The node it makes: `path::name`, or the path of a file or a folder" });
      if (node === undefined) return;
      nodeKind = await d.choose(
        KINDS.map(([id, label]) => ({ id, label })),
        { title: "Add a leaf that creates", prompt: `What is ${node}?` },
      );
      if (nodeKind === undefined) return;
    } else {
      node = await d.node({ title: `Add a leaf that ${role}`, prompt: "Search the code by name" });
      if (node === undefined) return;
    }
    const description = await d.input({ title: "Add a leaf", prompt: `Description: what does it do to ${node}? One line` });
    if (description === undefined) return;
    await this.send({ verb: "add", id: parent, role, node, ...(nodeKind === undefined ? {} : { node_kind: nodeKind }), description }, "Add");
  }

  /**
   * **New Task Here…** in a node's menu (`screens/02` §8): asks first, *an idea about this node* (a draft under the plan's top task, `about` the node: the core finds the top task and writes it by you) or *a leaf on it*
   * (TK24a's add: the part asked, what it does to the node, its description; the node is filled in). Escape cancels at any step, and nothing is written before the last answer.
   */
  async newHere(node: string): Promise<void> {
    const d = this.deps;
    const what = await d.choose(
      [
        { id: "idea", label: "An idea about this node", description: "a draft in the backlog, about it" },
        { id: "leaf", label: "A leaf on it", description: "one write on it, under a part of a plan" },
      ],
      { title: "New Task Here", prompt: node },
    );
    if (what === undefined) return;
    if (what === "idea") {
      const title = await d.input({ title: "An idea about this node", prompt: `The idea, in a line: about ${node}` });
      if (title === undefined) return;
      await this.send({ verb: "add", id: "", title, about: node }, "New Task Here");
      return;
    }
    const parts = (await d.rows()).filter((r) => r.kind === "parent" && r.allows.add);
    if (parts.length === 0) return void (await d.say("info", "No part of a plan takes a leaf: plan the work first (`vnoc task plan`).", []));
    const parent = await d.choose(
      parts.map((r) => ({ id: r.id, label: `${"  ".repeat(r.depth)}${r.number ?? ""} ${r.line}`.trim() })),
      { title: "A leaf on this node", prompt: "Under which part?" },
    );
    if (parent === undefined) return;
    const role = await d.choose(
      ROLES.map(([id, label, description]) => ({ id, label, description })),
      { title: "A leaf on this node", prompt: `What does it do to ${node}?` },
    );
    if (role === undefined) return;
    let target = node;
    let nodeKind: string | undefined;
    if (role === "creates") {
      const typed = await d.input({ title: "A leaf that creates", prompt: "The node it makes: `path::name`, or the path of a file or a folder", value: node });
      if (typed === undefined) return;
      target = typed;
      nodeKind = await d.choose(
        KINDS.map(([id, label]) => ({ id, label })),
        { title: "A leaf that creates", prompt: `What is ${target}?` },
      );
      if (nodeKind === undefined) return;
    }
    const description = await d.input({ title: "A leaf on this node", prompt: `Description: what does it do to ${target}? One line` });
    if (description === undefined) return;
    await this.send({ verb: "add", id: parent, role, node: target, ...(nodeKind === undefined ? {} : { node_kind: nodeKind }), description }, "New Task Here");
  }

  /** The title, the description or the why of a read edited in the panel (Enter keeps): sent as the core's `edit`. */
  async edit(id: string, field: "title" | "description" | "why", text: string, touch?: string): Promise<void> {
    await this.send({ verb: "edit", id, [field]: text, ...(touch === undefined ? {} : { touch }) }, "Edit");
  }

  /** `✎` on one of a task's own documents: the file opens in an editor tab; saving it sends the text (`saveDoc`). */
  editDoc(id: string, name: string): void {
    this.deps.openDoc(id, name);
  }

  /**
   * The viewer changed one of the task's own documents (`build/06` DOC1): marked `always` or not, put at a place, or taken away. It is sent as the core's own `edit --doc`, by you, and what came back is said. 🗑 asks first, in a
   * message with one button: dismissed, nothing is sent. Which documents may be changed, and where one may go, are the core's (it refuses a place that does not fit, and says why).
   */
  async doc(id: string, doc: string, change: TaskDocChange): Promise<void> {
    if ("remove" in change) {
      const yes = `Delete ${doc}`;
      if ((await this.deps.say("warn", `Delete ${doc}? Its file is taken away from the task.`, [yes])) !== yes) return;
    }
    await this.send({ verb: "edit", id, doc, ...change }, "Edit");
  }

  /** The text the editor tab of a document shows: the file as the core's panel has it (none: empty, a file that is not written yet). */
  async readDoc(id: string, name: string): Promise<string> {
    const answer = (await this.deps.request("vnoc/task", { id })) as { task: { sections: { documents: { docs: { kind: string; at: string; text: string | null; from: unknown }[] } } } | null };
    return answer.task?.sections.documents.docs.find((d) => d.kind === "file" && d.at === name && d.from === null)?.text ?? "";
  }

  /** Saving a document's editor tab: the whole text goes to the core's `edit --doc <name> --file`, by you. A refusal is said, and the save fails with it. */
  async saveDoc(id: string, name: string, text: string): Promise<void> {
    const answer = (await this.deps.request("vnoc/tasksDo", { verb: "edit", id, doc: name, text })) as TaskDoAnswer;
    if (answer.ok) return void (await this.deps.say("info", firstLine(answer.text), []));
    await this.deps.say("error", answer.text, []);
    throw new Error(firstLine(answer.text));
  }

  /** `+ document`: asks a name, the core makes the file (it refuses a name that has a folder in it, and says so), and it opens in an editor tab. A name the task has is only opened: what is written is never blanked. */
  async addDoc(id: string): Promise<void> {
    const name = (await this.deps.input({ title: "New document", prompt: "Its name: a file in this task's folder (spec.md, notes.md)" }))?.trim();
    if (name === undefined || name === "") return;
    const answer = (await this.deps.request("vnoc/task", { id })) as { task: { sections: { documents: { docs: { kind: string; at: string; from: unknown }[] } } } | null };
    const has = answer.task?.sections.documents.docs.some((d) => d.kind === "file" && d.at === name && d.from === null) ?? false;
    if (!has) {
      const done = (await this.deps.request("vnoc/tasksDo", { verb: "edit", id, doc: name, text: "" })) as TaskDoAnswer;
      if (!done.ok) {
        await this.deps.say("error", done.text, []);
        return;
      }
    }
    this.deps.openDoc(id, name);
  }

  /** **Open** on a page for people (`.html`): a tab of its own, *likes-flow.html · Add likes*, in the sandboxed viewer. Which documents are pages is the core's (`page` on a row of the panel's Documents). */
  async openPage(ref: TaskPageRef): Promise<void> {
    this.deps.openPage(ref, (await this.page(ref)).title);
  }

  /** What the tab of a page shows: its title and its text. A file of a task's folder is read as the core's panel has it; a `path`, as the editor has it. `text: null`: it is not there any more. */
  async readPage(ref: TaskPageRef): Promise<{ title: string; text: string | null }> {
    return this.page(ref);
  }

  private async page(ref: TaskPageRef): Promise<{ title: string; text: string | null }> {
    const answer = (await this.deps.request("vnoc/task", { id: ref.id })) as { task: { row: { line: string }; sections: { documents: { docs: { kind: string; at: string; text: string | null; from: unknown }[] } } } | null };
    const text = ref.file !== undefined ? (answer.task?.sections.documents.docs.find((d) => d.kind === "file" && d.at === ref.file && d.from === null)?.text ?? null) : await this.deps.repoText(ref.path);
    // *likes-flow.html · Add likes*: the page's file name, and the task's line as the core's panel says it
    const name = (ref.file ?? ref.path).split("/").pop() ?? "";
    const line = answer.task?.row.line ?? "";
    return { title: line === "" ? name : `${name} · ${line}`, text };
  }

  /** *As the agent reads it*: the text `vnoc task show <id>` prints, whole, in a read-only tab (`vnoc-task:/<id>/brief.txt`). */
  openBrief(id: string): void {
    this.deps.openBrief(id);
  }

  /** The agent's brief as the core says it now (it is read again each time the tab is opened). */
  async readBrief(id: string): Promise<string> {
    const answer = (await this.deps.request("vnoc/task", { id })) as { task: { agent_brief?: string } | null };
    return answer.task?.agent_brief ?? "";
  }

  /** A drop in the tree: the core's `move`, and what it said. */
  async move(id: string, to: { under?: string; before?: string; after?: string }): Promise<void> {
    await this.send({ verb: "move", id, ...to }, "Move");
  }

  /** *Move to…* in a row's menu: the row it goes to, then where beside it. Whether it may go under the row is the row's own flag, the core's. */
  async moveTo(id: string): Promise<void> {
    const rows = (await this.deps.rows()).filter((r) => r.id !== id);
    const target = await this.deps.choose(
      rows.map((r) => ({ id: r.id, label: `${"  ".repeat(r.depth)}${r.number ?? ""} ${r.line}`.trim() })),
      { title: "Move to…", prompt: "The task it goes beside or under" },
    );
    if (target === undefined) return;
    const row = rows.find((r) => r.id === target);
    const places: Choice[] = [
      { id: "after", label: "After it" },
      { id: "before", label: "Before it" },
      ...(row?.allows.add ? [{ id: "under", label: "Under it" }] : []),
    ];
    const place = await this.deps.choose(places, { title: "Move to…", prompt: "Where?" });
    if (place === undefined) return;
    await this.move(id, { [place]: target });
  }

  /** *Restore a deleted plan…* in the TASKS menu: a pick of the trash's entries, newest first, as the core listed them. */
  async restore(): Promise<void> {
    const trash = (await this.deps.request("vnoc/tasksTrash")) as TasksTrash;
    if (trash.rows.length === 0) return void (await this.deps.say("info", trash.message ?? "the trash is empty", []));
    const entry = await this.deps.choose(
      trash.rows.map((r) => ({ id: r.entry, label: r.line, description: `${r.tasks} ${r.tasks === 1 ? "task" : "tasks"}`, detail: `deleted ${r.when} · ${r.ago} ago` })),
      { title: "Restore a deleted plan", prompt: "Which one comes back?" },
    );
    if (entry === undefined) return;
    await this.send({ verb: "restore", id: entry }, "Restore");
  }
}

/** What a leaf does to its node, as the core's `add` takes it: the word, how it is shown, and what it means. */
const ROLES: [string, string, string][] = [
  ["creates", "+ creates", "a node that is not in the code yet"],
  ["changes", "✎ changes", "a node that is there"],
  ["adds", "⊕ adds to", "a node several leaves add to"],
  ["removes", "− removes", "a node that goes"],
];

/** What a `creates` makes. */
const KINDS: [string, string][] = [
  ["function", "a function"],
  ["class", "a class"],
  ["file", "a file"],
  ["folder", "a folder"],
];
