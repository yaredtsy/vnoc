import type { ReactNode } from "react";

import { BarButton } from "@/components/BarButton.tsx";
import { Button } from "@/components/ui/button.tsx";
import { cn } from "@/lib/utils.ts";
import type { TaskBoardCard, TaskButton, TaskListRow, TasksBoard } from "@vnoc/shared/tasks.ts";
import { StateMark } from "../../task/look/StateMark.tsx";
import { TaskCard } from "../../task/look/TaskCard.tsx";
import { TaskRow } from "../../task/look/TaskRow.tsx";
import { TONE_COLOR, dueLook } from "../due.ts";

/** What the Board does with a click and a pointer: the page's own selection, focus and hover; the host's button for *Approve*. **There is no drag:** a card does not move (TK35). */
export interface BoardActions {
  select(id: string): void;
  /** `⌖` or a double-click on a parent: the page goes in */
  focus(id: string): void;
  /** a button of the proposed line: the core's *Approve*, sent as any button of the panel is */
  press(id: string, button: TaskButton): void;
  /** `cards · leaves` in the head */
  show(show: "cards" | "leaves"): void;
  /** the pointer is on a card (or left it: null) */
  hover(id: string | null): void;
}

/** *Needs you* and *Review* are tinted with the theme's warning colour, faint: they are yours (`screens/02` §5.3). */
const TINT = "bg-[color-mix(in_srgb,var(--vscode-editorWarning-foreground,#cca700)_9%,transparent)]";

/**
 * **The Board** (docs/29-tasks/screens/02 §5.3), read only: five columns side by side, each with its head and count; the cards are the task cards, a waiting one dim with what it waits for; the proposed line under the
 * columns, each with its *Approve*; a click selects, a double-click or `⌖` on a parent goes in; **hovering a card lights the cards that meet it** (the core's `meets`, nothing is worked out here). With `leaves` the cards
 * are in rows by the focus's children, each row with its head. **Nothing here is counted, ordered or worded**: it draws what the core gave.
 */
export function BoardView({ view, selected, hovered, actions }: { view: TasksBoard; selected: string | null; hovered: string | null; actions: BoardActions }) {
  const lit = new Set<string>(hovered === null ? [] : (findCard(view, hovered)?.meets.map((m) => m.id) ?? []));
  const head = (row: TaskListRow): ReactNode => (
    <TaskRow
      list
      face={row}
      kind={row.kind}
      selected={row.id === selected}
      focused={false}
      onClick={() => actions.select(row.id)}
      after={row.has_children && <BarButton icon="target" label={`Focus the page on ${row.number ?? ""} ${row.line}`.trim()} data-part="focus" className="size-[18px] flex-none" onClick={() => actions.focus(row.id)} />}
    />
  );
  if (view.empty !== null) {
    return (
      <p data-part="board-empty" className="px-4 py-3 text-[13px] text-muted-foreground">
        {view.empty}
      </p>
    );
  }
  return (
    <div data-part="board" data-show={view.head.show} className="flex min-h-0 min-w-0 flex-1 flex-col overflow-auto px-3 py-2">
      <div data-part="board-head" className="flex flex-none items-baseline gap-3 pb-2 text-[12px]">
        <span data-part="board-size" className="text-muted-foreground">
          {view.head.size}
        </span>
        <span className="min-w-0 flex-1" />
        <span role="group" aria-label="What a card is" data-part="board-show" className="flex items-center gap-1 text-muted-foreground">
          {(["cards", "leaves"] as const).map((s, i) => (
            <span key={s} className="flex items-center gap-1">
              {i > 0 && <span aria-hidden>·</span>}
              <button type="button" data-show-button={s} aria-pressed={view.head.show === s} className={cn("px-0.5 hover:text-foreground", view.head.show === s && "font-semibold text-foreground")} onClick={() => actions.show(s)}>
                {s}
              </button>
            </span>
          ))}
        </span>
      </div>
      <div data-part="board-grid" className="grid min-w-[760px] flex-none grid-cols-5 gap-x-2 gap-y-1">
        {view.columns.map((c) => (
          <div key={c.key} data-column-head={c.key} data-yours={c.yours ? "" : undefined} data-tint={c.yours ? "" : undefined} className={cn("flex min-w-0 flex-col rounded-t-md px-2 py-1 text-[12px]", c.yours && TINT)}>
            <span className="flex items-baseline gap-1.5">
              <span data-part="column-title" className="font-semibold">
                {c.title}
              </span>
              <span data-part="column-count" className="text-muted-foreground tabular-nums">
                {c.count}
              </span>
              {c.yours && (
                <span data-part="column-yours" className="text-[11px] text-muted-foreground">
                  yours
                </span>
              )}
            </span>
            {c.count === 0 && (
              <span data-part="column-empty" className="text-[11px] text-muted-foreground">
                {c.empty}
              </span>
            )}
          </div>
        ))}
        {view.lanes.map((lane, i) => (
          <div key={lane.head?.id ?? `lane-${i}`} data-lane={lane.head?.id ?? ""} className="contents">
            {lane.head !== null && (
              <div data-part="lane-head" className="col-span-5 mt-1 min-w-0 border-t border-t-border pt-1">
                {head(lane.head)}
              </div>
            )}
            {lane.cells.map((cell) => {
              const yours = view.columns.find((c) => c.key === cell.column)?.yours === true;
              return (
                <div key={cell.column} data-cell={cell.column} data-tint={yours ? "" : undefined} className={cn("flex min-h-[8px] min-w-0 flex-col gap-2 rounded-b-md px-1 pb-2", yours && TINT)}>
                  {cell.cards.map((card) => (
                    <div key={card.id} data-card={card.id} data-column={card.column} data-meets={card.meets.map((m) => m.id).join(",")}>
                      <BoardCardView card={card} selected={card.id === selected} lit={lit.has(card.id)} hovered={card.id === hovered} actions={actions} />
                    </div>
                  ))}
                </div>
              );
            })}
          </div>
        ))}
      </div>
      {view.proposed.length > 0 && (
        <div data-part="board-proposed" className="mt-3 flex flex-none flex-col gap-1 border-t border-t-border pt-2">
          {view.proposed.map((p) => (
            <div key={p.id} data-proposed={p.id} className="flex min-w-0 items-center gap-2 text-[12px]">
              <StateMark mark={p.mark} state={p.state} />
              <button type="button" data-part="proposed-line" className="flex min-w-0 items-baseline gap-1.5 text-left hover:underline" onClick={() => actions.select(p.id)}>
                {p.number !== null && <span className="flex-none text-[11px] text-muted-foreground tabular-nums">{p.number}</span>}
                <span data-part="line" className="min-w-0 truncate font-semibold">
                  {p.line}
                </span>
              </button>
              <span data-part="proposed-words" className="min-w-0 truncate text-muted-foreground">
                {p.words}
              </span>
              <span className="min-w-0 flex-1" />
              {p.buttons.map((b) => (
                <Button key={b.verb} type="button" size="xs" variant={b.primary ? "secondary" : "ghost"} data-part="approve" data-verb={b.verb} onClick={() => actions.press(p.id, b)}>
                  {b.label}
                </Button>
              ))}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

/** One card: the task card, with the core's own words and dates, dim when it waits, lit when the card under the pointer meets it. */
function BoardCardView({ card, selected, lit, hovered, actions }: { card: TaskBoardCard; selected: boolean; lit: boolean; hovered: boolean; actions: BoardActions }) {
  const look = card.due === null ? null : dueLook(card.due);
  return (
    <TaskCard
      face={card}
      kind={card.kind}
      dim={card.waiting}
      lit={lit}
      hovered={hovered}
      selected={selected}
      meta={{ size: card.size.text, due: look === null ? null : { text: look.text, title: look.title, color: TONE_COLOR[look.tone] } }}
      onClick={() => actions.select(card.id)}
      onFocus={card.has_children ? () => actions.focus(card.id) : undefined}
      onHover={(on) => actions.hover(on ? card.id : null)}
    />
  );
}

/** The card with this id, in whichever lane it is. */
function findCard(view: TasksBoard, id: string): TaskBoardCard | undefined {
  for (const lane of view.lanes) for (const cell of lane.cells) for (const card of cell.cards) if (card.id === id) return card;
  return undefined;
}
