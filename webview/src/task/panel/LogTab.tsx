import type { TaskPanel } from "@vnoc/shared/tasks.ts";

/** The Log tab: what happened to the task, oldest first, one entry to a line: when, who, what kind of record, and what it says. The core made every word, and the order. */
export function LogTab({ panel }: { panel: TaskPanel }) {
  return (
    <div data-part="log" className="min-h-0 flex-1 overflow-y-auto px-3 py-2 text-[12px]">
      <div className="grid grid-cols-[max-content_max-content_max-content_1fr] gap-x-3 gap-y-0.5">
        {panel.log.map((entry) => (
          <div key={entry.id} data-part="entry" className="contents">
            <span className="text-muted-foreground tabular-nums" title={entry.at}>
              {entry.when}
            </span>
            <span className="font-bold">{entry.by}</span>
            <span className="text-muted-foreground">{entry.kind}</span>
            <span className="min-w-0 break-words">{entry.text}</span>
          </div>
        ))}
      </div>
      {panel.log_problems.map((problem) => (
        <p key={problem} data-part="problem" className="mt-1 text-[color:var(--vscode-editorWarning-foreground,#cca700)]">
          {problem}
        </p>
      ))}
    </div>
  );
}
