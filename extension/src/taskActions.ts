import type { TaskAsk, TaskButton, TaskDoAnswer } from "@vnoc/shared/tasks.ts";

// What a click on a button of a task does in the host (docs/29-tasks/build/05 TK24). The button, with what it asks first, is the core's (`vnoc/task`, `vnoc/tasksTurn`): this file asks it in VS Code's own
// input box (one line, Enter sends, Escape cancels), a pick or one yes, sends the verb to the core (`vnoc/tasksDo`, by you) and says what came back. It decides nothing about a task (P1).
// No `vscode` in it: what the host gives it is in `TaskActionDeps`.

export type Level = "info" | "warn" | "error";

export interface TaskActionDeps {
  /** a request to the core */
  request(method: "vnoc/tasksDo", params: object): Promise<unknown>;
  /** a message, with the buttons it offers; the answer is the button clicked, or undefined when it was dismissed */
  say(level: Level, text: string, buttons: string[]): Promise<string | undefined>;
  /** one line in the input box at the top of the window; undefined: Escape */
  input(options: { title: string; prompt: string }): Promise<string | undefined>;
  /** some of the choices, picked in a list; undefined: Escape */
  pick(items: { id: string; label: string }[], options: { title: string; prompt: string }): Promise<string[] | undefined>;
  /** the task's panel opens: what `look` does */
  select(id: string): void;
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
    const params: { verb: string; id: string; line?: string; without?: string[] } = { verb: button.verb, id };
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
    let answer: TaskDoAnswer;
    try {
      answer = (await this.deps.request("vnoc/tasksDo", params)) as TaskDoAnswer;
    } catch (e) {
      await this.deps.say("error", `${button.label} did not reach the core: ${String((e as Error).message ?? e)}`, []);
      return;
    }
    if (answer.ok) await this.deps.say("info", firstLine(answer.text), []);
    else await this.deps.say("error", answer.text, []);
  }
}
