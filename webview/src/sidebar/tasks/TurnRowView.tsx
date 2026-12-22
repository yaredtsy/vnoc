import { Button } from "@/components/ui/button.tsx";
import type { TaskButton, TaskTurnRow } from "@vnoc/shared/tasks.ts";
import { type Face, TaskRow } from "../../task/look/TaskRow.tsx";
import { doButton } from "./store.ts";

/** What a row of *Your turn* has of a task row: its mark and state, its number and its line. The rest of a row it has not. */
const faceOf = (row: TaskTurnRow): Face => ({ id: row.id, number: row.number, mark: row.mark, state: row.state, role: null, line: row.line, node: null, right: null, done: null, all: null, dropped: 0, bar: [], chips: [] });

/**
 * One row of *Your turn* (docs/29-tasks/screens/01 §4): **the task row** (mark, number, line), then under it what it is in a few words, how long it has waited, and the core's button. It draws the row as it
 * came; a click on the row selects the task (the panel shows it, with every verb it has), and a click on a button sends the button's verb back (`look` selects). A proposal has its words, before and after, and two buttons.
 */
export function TurnRowView({ row, selected, onClick, onButton }: { row: TaskTurnRow; selected: boolean; onClick: () => void; onButton?: (button: TaskButton) => void }) {
  return (
    <TaskRow
      list
      strong
      face={faceOf(row)}
      kind={row.kind}
      selected={selected}
      focused={false}
      onClick={onClick}
      right={row.waited ?? undefined}
      second={
        <>
          <span data-part="about" className="truncate text-[11px] text-muted-foreground">
            {row.about}
            {row.holds_up > 0 && ` · holds up ${row.holds_up}`}
          </span>
          {row.words?.map((words) => (
            <span key={words} data-part="words" title={words} className="line-clamp-3 break-words text-[11px] leading-4">
              {words}
            </span>
          ))}
        </>
      }
      after={row.buttons.map((b) => (
        <Button key={b.verb} type="button" variant={b.primary ? "default" : "outline"} size="xs" data-verb={b.verb} className="flex-none" onClick={() => (onButton ? onButton(b) : doButton(row.id, b))}>
          {b.label}
        </Button>
      ))}
    />
  );
}
