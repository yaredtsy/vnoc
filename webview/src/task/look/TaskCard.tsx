import type { ReactNode } from "react";

import { BarButton } from "@/components/BarButton.tsx";
import { cn } from "@/lib/utils.ts";
import { Chip } from "./Chip.tsx";
import { type Face, TaskRow } from "./TaskRow.tsx";
import { QUIET_COLOR, markColor } from "./marks.ts";

/** What a card says under its row, besides the task: its size, and its date with the colour of its tone. Every word is the core's (`size.text`, `due.text`); the page chooses the colour. */
export interface CardMeta {
  /** `5 nodes · 3 files`, or the leaf's folder; empty: nothing */
  size: string;
  due: { text: string; title: string; color: string | undefined } | null;
}

/**
 * **The task card** (docs/29-tasks/screens/02 §4): the task row on two lines, with the bar for a parent. The first line is the row (mark, number, role, name, the bar, `done/all`, who has it); the second is what it
 * is: the state's word, its size, its date and **its chips** (`meets 2`: a chip has its own room on the second line, so that the name, the bar, `done/all` and `⌖` of the first keep theirs at the card's usual width). It is one more part of the one look, built with its first user, the Overview, and it is the Board's card later. A click selects, and a double-click or `⌖` on a parent
 * goes in (the focus). A card is never narrower than its number and mark: the page lays cards out in a grid that does not shrink them below that.
 * On the Board (TK35) it is **dim** when it waits (its name; what it waits for stays as plain as any right word), **lit** when the pointer is on a card that meets it, and `onHover` says when the pointer is on it.
 */
export function TaskCard({ face, kind, meta, selected, onClick, onFocus, dim, lit, hovered, onHover }: { face: Face; kind: string; meta: CardMeta; selected: boolean; onClick: () => void; onFocus?: () => void; dim?: boolean; lit?: boolean; hovered?: boolean; onHover?: (on: boolean) => void }): ReactNode {
  const color = markColor(face.state);
  // the state's word is on the second line: a right word that only says it again (`proposed`, `draft`) is left off, for the name's room
  const short: Face = face.right !== null && (face.right.kind === "proposed" || face.right.kind === "draft") ? { ...face, right: null } : face;
  // *quiet for 40 min* is on the second line too
  const first: Face = { ...short, chips: [], quiet: null };
  return (
    <div
      data-part="task-card"
      data-task={face.id}
      data-kind={kind}
      data-dim={dim ? "" : undefined}
      data-lit={lit ? "" : undefined}
      data-hovered={hovered ? "" : undefined}
      className={cn("min-w-0 overflow-hidden rounded-md border bg-card", selected ? "border-[color:var(--ring)]" : "border-border", lit && "ring-2 ring-[color:var(--ring)]", hovered && "ring-1 ring-[color:var(--ring)]")}
      onDoubleClick={(e) => !(e.target as Element).closest("button") && onFocus?.()}
      onMouseEnter={onHover && (() => onHover(true))}
      onMouseLeave={onHover && (() => onHover(false))}
    >
      <TaskRow
        list
        plainBar
        face={first}
        kind={kind}
        dim={dim}
        selected={selected}
        focused={false}
        onClick={onClick}
        after={onFocus && <BarButton icon="target" label={`Focus the page on ${face.number ?? ""} ${face.line}`.trim()} data-part="focus" className="size-[18px] flex-none" onClick={onFocus} />}
      />
      <span data-part="card-meta" className="flex min-w-0 flex-wrap items-center gap-x-1.5 px-2 pb-1 pl-[34px] text-[11px] text-muted-foreground">
        <span data-part="card-state" className={cn(color === undefined && "text-muted-foreground")} style={color === undefined ? undefined : { color }}>
          {face.state}
        </span>
        {face.quiet != null && (
          <span data-part="quiet" style={{ color: QUIET_COLOR }}>
            · {face.quiet}
          </span>
        )}
        {meta.size !== "" && <span data-part="card-size">· {meta.size}</span>}
        {meta.due !== null && (
          <span data-part="card-due" title={meta.due.title} style={meta.due.color === undefined ? undefined : { color: meta.due.color }}>
            · {meta.due.text}
          </span>
        )}
        {face.chips.length > 0 && (
          <span data-part="chips" className="flex flex-none gap-1">
            {face.chips.map((chip) => (
              <Chip key={chip.mark} chip={chip} />
            ))}
          </span>
        )}
      </span>
    </div>
  );
}
