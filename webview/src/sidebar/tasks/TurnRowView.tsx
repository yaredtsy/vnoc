import { Button } from "@/components/ui/button.tsx";
import { cn } from "@/lib/utils.ts";
import type { TaskTurnRow } from "@vnoc/shared/tasks.ts";
import { doButton } from "./store.ts";

/**
 * One row of *Your turn* (docs/29-tasks/screens/01 §4): its mark, its number, its line, what it is in a few words, how long it has waited, and the core's button. It draws the row as it came; a click on the
 * row selects the task (the panel shows it, with every verb it has), and a click on the button sends the button's verb back (`look` selects).
 */
export function TurnRowView({ row, selected, onClick }: { row: TaskTurnRow; selected: boolean; onClick: () => void }) {
  return (
    <div
      role="listitem"
      data-task={row.id}
      data-kind={row.kind}
      aria-current={selected}
      title={`${row.number ?? ""} ${row.line} · ${row.about} · ${row.id}`.trim()}
      className={cn(
        "flex min-h-[38px] flex-none cursor-pointer items-center gap-1.5 border-l-2 py-0.5 pr-2 pl-2 text-[13px]",
        selected ? "border-l-[color:var(--ring)] bg-[color:var(--list-inactive-bg)] text-[color:var(--list-inactive-fg)]" : "border-l-transparent hover:bg-[color:var(--list-hover-bg)]",
      )}
      onClick={(e) => !(e.target as Element).closest("button") && onClick()}
    >
      <span data-part="mark" className="w-3.5 flex-none text-center text-[12px] text-[color:var(--vscode-editorWarning-foreground,#cca700)]">
        {row.mark}
      </span>
      <span className="flex min-w-0 flex-1 flex-col leading-[17px]">
        <span className="flex min-w-0 items-baseline gap-1">
          {row.number !== null && (
            <span data-part="number" className="flex-none text-[11px] text-muted-foreground tabular-nums">
              {row.number}
            </span>
          )}
          <span data-part="line" className="min-w-0 truncate font-bold">
            {row.line}
          </span>
        </span>
        <span data-part="about" className="truncate text-[11px] text-muted-foreground">
          {row.about}
          {row.holds_up > 0 && ` · holds up ${row.holds_up}`}
        </span>
      </span>
      {row.waited !== null && (
        <span data-part="waited" className="flex-none text-[11px] text-muted-foreground tabular-nums">
          {row.waited}
        </span>
      )}
      {row.buttons.map((b) => (
        <Button key={b.verb} type="button" variant={b.primary ? "default" : "outline"} size="xs" data-verb={b.verb} className="flex-none" onClick={() => doButton(row.id, b)}>
          {b.label}
        </Button>
      ))}
    </div>
  );
}
