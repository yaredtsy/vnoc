import type { Dialogs } from "./editor.ts";

// What a person chose from a menu has nowhere else to report: what goes wrong is a message. The one place that says it, for every command of every side.

export function saying<A extends unknown[], R>(dialogs: Pick<Dialogs, "say">, run: (...args: A) => R) {
  return async (...args: A): Promise<Awaited<R> | undefined> => {
    try {
      return await run(...args);
    } catch (e) {
      void dialogs.say("error", `V-NOC: ${(e as Error).message ?? e}`);
    }
  };
}
