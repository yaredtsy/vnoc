// What one project has to say, for *Show Log* (docs/38-standalone/04-the-shell.md §2): its last lines, in memory. The same lines go to `server.log` with
// those of every project; these are one project's and no other's. Nothing that is a key, a token or a ticket is ever given to a project to log.

export const LOG_LINES = 200;
/** A line of a program that prints without end is cut here. */
const LINE_LENGTH = 2000;

export interface LogLines {
  /** `said` may be more than one line */
  add(said: string): void;
  text(): string;
}

export function logLines(most = LOG_LINES, now: () => Date = () => new Date()): LogLines {
  const lines: string[] = [];
  return {
    add(said) {
      const at = now().toTimeString().slice(0, 8);
      for (const line of said.split(/\r?\n/)) {
        if (line !== "") lines.push(`${at} ${line.length > LINE_LENGTH ? `${line.slice(0, LINE_LENGTH)}…` : line}`);
      }
      lines.splice(0, lines.length - most);
    },
    text: () => lines.join("\n"),
  };
}
