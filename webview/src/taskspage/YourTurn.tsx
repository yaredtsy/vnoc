import { useEffect } from "react";

import { cn } from "@/lib/utils.ts";
import type { TaskButton, TasksTurn } from "@vnoc/shared/tasks.ts";
import { TurnRowView } from "../sidebar/tasks/TurnRowView.tsx";
import { doButton, selectTask } from "../sidebar/tasks/store.ts";

/**
 * *Your turn* on the Tasks page (docs/29-tasks/screens/02 §5): everything that waits for a person, in one list that drops over the view from the head: the task rows of *Your turn*, the longest waiting first, each with
 * its button. A click selects the task and closes the list; the view under it keeps its focus and its scroll. *Look* is a selection and nothing else; any other button is the verb the core gave it.
 */
export function YourTurn({ turn, selected, onClose }: { turn: TasksTurn | null; selected: string | null; onClose: () => void }) {
  useEffect(() => {
    const key = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [onClose]);
  const look = (id: string) => {
    selectTask(id);
    onClose();
  };
  const press = (id: string, button: TaskButton) => (button.verb === "look" ? look(id) : doButton(id, button));
  return (
    <div role="dialog" aria-label="Your turn" data-part="your-turn" className={cn("absolute top-[58px] right-2 z-30 max-h-[calc(100%-70px)] w-[min(560px,calc(100%-16px))] overflow-y-auto rounded-md border border-border bg-popover text-popover-foreground shadow-md")}>
      {turn === null ? null : turn.rows.length === 0 ? (
        <p data-part="empty" className="px-3 py-2 text-[12px] text-muted-foreground">
          {turn.message}
        </p>
      ) : (
        <div role="list" aria-label="Your turn">
          {turn.rows.map((r) => (
            <TurnRowView key={`${r.id}:${r.kind}:${r.since}:${r.buttons[0]?.verb}`} row={r} selected={r.id === selected} onClick={() => look(r.id)} onButton={(b) => press(r.id, b)} />
          ))}
        </div>
      )}
    </div>
  );
}
