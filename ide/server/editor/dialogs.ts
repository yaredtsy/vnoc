import type { Dialogs, InputOptions, PickItem, PickOptions } from "@vnoc/host/editor.ts";

import type { Answered, Ask, ToShell } from "../../wire.ts";

// Messages, questions, lists and boxes (docs/38-standalone/04-the-shell.md §2): the shell draws them, and answers by the number of each. A question
// that the tab did not answer when it went, or the project closed, is undefined, as one that was dismissed. Progress without a title is the thin line
// above the sidebar.

export interface DialogsOptions {
  tell(message: ToShell): void;
  /** there is a tab to ask */
  there(): boolean;
  log(line: string): void;
  /** something is being read, or nothing is any more */
  busy(is: boolean): void;
}

export interface BrowserDialogs extends Dialogs {
  /** what the shell answered, typed or moved to */
  receive(message: Answered): void;
  /** the tab is gone or the project closes: every open question is answered with nothing */
  close(): void;
  /** what a tab that connects is shown again: the progress messages that still run */
  reopen(): void;
  isBusy(): boolean;
}

interface Open {
  settle(value: unknown): void;
  /** an input box: the words of a text, sent again */
  typing?(value: string, choice: number): void;
  /** the text a box cannot accept */
  refused?(value: { value: string; choice: number }): boolean;
  /** a list that shows what its rows are about */
  active?(index: number): void;
}

const isTyped = (value: unknown): value is { value: string; choice: number } =>
  typeof value === "object" && value !== null && typeof (value as { value?: unknown }).value === "string" && typeof (value as { choice?: unknown }).choice === "number";

export function createDialogs({ tell, there, log, busy }: DialogsOptions): BrowserDialogs {
  let number = 0;
  const open = new Map<number, Open>();
  /** the progress messages that run, by number */
  const running = new Map<number, string>();
  let reading = 0;

  /** Asks the shell and waits. `answer`: the value it sent, made into what the caller gets. */
  function ask<T>(question: Ask, answer: (value: unknown) => T, more: Omit<Open, "settle"> = {}): Promise<T | undefined> {
    if (!there()) {
      log(`nobody is there to ask: ${question.kind === "say" || question.kind === "confirm" ? question.text : "title" in question ? question.title : question.kind}`);
      return Promise.resolve(undefined);
    }
    const id = ++number;
    return new Promise((resolve) => {
      open.set(id, { ...more, settle: (value) => resolve(value === undefined ? undefined : answer(value)) });
      tell({ ask: id, ...question });
    });
  }

  const oneOf = (buttons: string[]) => (value: unknown) => buttons.find((b) => b === value);

  return {
    say(level, text, buttons = []) {
      log(`${level}: ${text}`);
      return ask({ kind: "say", level, text, buttons }, oneOf(buttons));
    },

    async progress(title, run) {
      if (title === null) {
        if (reading++ === 0) busy(true);
        try {
          return await run();
        } finally {
          if (--reading === 0) busy(false);
        }
      }
      const id = ++number;
      running.set(id, title);
      if (there()) tell({ ask: id, kind: "progress", title });
      try {
        return await run();
      } finally {
        running.delete(id);
        if (there()) tell({ ask: id, kind: "done" });
      }
    },

    confirm: (text, buttons, detail, warn) => ask({ kind: "confirm", text, buttons, detail, warn }, oneOf(buttons)),

    pick<T extends PickItem>(items: T[], { title, placeholder, match, onActive }: PickOptions<T>) {
      // what the shell draws of an item, and nothing else that it holds
      const shown = items.map(({ label, description, detail, icon, heading, picked }): PickItem => ({ label, description, detail, icon, heading, picked }));
      const at = (value: unknown) => (typeof value === "number" && items[value] && !items[value].heading ? items[value] : undefined);
      return ask({ kind: "pick", title, placeholder, match, items: shown }, at, {
        active: onActive && ((index) => {
          const item = at(index);
          if (item) onActive(item);
        }),
      });
    },

    input({ value, words }: InputOptions) {
      const box = (text: string, choice: number): Ask => ({ kind: "input", value, words: words(text, choice), at: { value: text, choice } });
      const id = number + 1;
      return ask(box(value, 0), (answer) => (isTyped(answer) ? { value: answer.value, choice: answer.choice } : undefined), {
        typing: (text, choice) => tell({ ask: id, ...box(text, choice) }),
        refused: (answer) => words(answer.value, answer.choice).problem !== undefined,
      });
    },

    receive(message) {
      if ("answer" in message) {
        const held = open.get(message.answer);
        if (!held) return;
        // a text the box cannot accept stays in it, with what is wrong with it
        if (isTyped(message.value) && held.refused?.(message.value)) return held.typing!(message.value.value, message.value.choice);
        open.delete(message.answer);
        held.settle(message.value);
      } else if ("typing" in message) {
        if (typeof message.value === "string" && typeof message.choice === "number") open.get(message.typing)?.typing?.(message.value, message.choice);
      } else open.get(message.active)?.active?.(message.value);
    },

    close() {
      const held = [...open.values()];
      open.clear();
      for (const one of held) one.settle(undefined);
    },

    reopen() {
      for (const [id, title] of running) tell({ ask: id, kind: "progress", title });
    },

    isBusy: () => reading > 0,
  };
}
