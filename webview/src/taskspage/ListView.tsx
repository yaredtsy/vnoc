import { useEffect, useMemo, useRef, useState } from "react";

import { BarButton } from "@/components/BarButton.tsx";
import { Button } from "@/components/ui/button.tsx";
import { DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu.tsx";
import { cn } from "@/lib/utils.ts";
import type { TasksList } from "@vnoc/shared/tasks.ts";
import { COLUMNS, arrowOf, fitHidden, nextSort, shownColumns, templateOf } from "./columns.ts";
import { type Item, isTree } from "./items.ts";
import { ListRowView } from "./ListRowView.tsx";
import { setGroup, setOpen, setShow, setSort, toggleColumn, usePage } from "./store.ts";
import { ROW_H, scrollTo, windowOf } from "./window.ts";
import { request } from "../host.ts";

/** How a group is said in the *group* menu. */
const GROUPS: { by: string; label: string }[] = [
  { by: "plan", label: "the plan" },
  { by: "state", label: "state" },
  { by: "file", label: "the node's file" },
  { by: "who", label: "who has it" },
  { by: "kind", label: "kind" },
  { by: "due", label: "due" },
];

const groupLabel = (by: string) => GROUPS.find((g) => g.by === by)?.label ?? (by.startsWith("label:") ? by.slice("label:".length) : by);

/**
 * The List (docs/29-tasks/screens/02 §5.2): the plan as a table. A line over it says what is under the focus (the core's summary) and has the *group* and *show* menus and the columns' menu; under it the heads (a click
 * sorts by that column), then the rows, **drawn only for what is on screen** (§9: a plan of a thousand tasks scrolls like one of ten). It draws the core's List and decides nothing about a task.
 */
export function ListView({ list, items, selected, cursor, onSelect, onZoom, scroller, width }: { list: TasksList; items: readonly Item[]; selected: string | null; cursor: string | null; onSelect: (id: string) => void; onZoom: (id: string) => void; scroller: React.RefObject<HTMLDivElement | null>; width: number | null }) {
  const kept = usePage((s) => s.kept);
  const [top, setTop] = useState(0);
  const [height, setHeight] = useState(480);
  const [room, setRoom] = useState<number | null>(null);
  const open = useMemo(() => new Set(kept.open), [kept.open]);
  const tree = isTree(list);
  // what is hidden: what was hidden, and the last columns when there is no room for them all
  const hidden = useMemo(() => fitHidden(kept.hidden, room), [kept.hidden, room]);
  const template = templateOf(hidden);
  // the box's height, as laid out: the rows drawn are those in it
  useEffect(() => {
    const box = scroller.current;
    if (!box) return;
    const measure = () => (setHeight(box.clientHeight), setRoom(box.clientWidth));
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(box);
    return () => watch.disconnect();
  }, [scroller]);
  // the key's row is brought into view with the least movement
  const at = cursor === null ? -1 : items.findIndex((i) => i.kind === "row" && i.row.id === cursor);
  useEffect(() => {
    const box = scroller.current;
    if (box && at >= 0) {
      const to = scrollTo(at, box.scrollTop, box.clientHeight);
      if (to !== box.scrollTop) box.scrollTop = to;
    }
  }, [at, scroller]);
  const { start, end } = windowOf(items.length, top, height);
  const labelKeys = list.label_keys;
  return (
    <div className="flex min-h-0 min-w-0 flex-1 flex-col" data-part="list" style={width === null ? undefined : { width }}>
      <div className="flex h-[26px] flex-none items-center gap-2 px-3 text-[12px] text-muted-foreground" data-part="list-head">
        <span data-part="summary" className="min-w-0 truncate">
          {list.summary}
          {list.found !== null && ` · ${list.found} found`}
        </span>
        <span className="min-w-0 flex-1" />
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button type="button" variant="ghost" size="xs" data-part="group-menu" />}>group: {groupLabel(kept.group)} ▾</DropdownMenuTrigger>
          <DropdownMenuContent>
            {[...GROUPS, ...labelKeys.map((k) => ({ by: `label:${k}`, label: `label: ${k}` }))].map((g) => (
              <DropdownMenuCheckboxItem key={g.by} checked={kept.group === g.by} closeOnClick data-group={g.by} onClick={() => setGroup(g.by)}>
                {g.label}
              </DropdownMenuCheckboxItem>
            ))}
          </DropdownMenuContent>
        </DropdownMenu>
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button type="button" variant="ghost" size="xs" data-part="show-menu" />}>show: {kept.show} ▾</DropdownMenuTrigger>
          <DropdownMenuContent>
            {(["all", "leaves"] as const).map((s) => (
              <DropdownMenuCheckboxItem key={s} checked={kept.show === s} closeOnClick data-show={s} onClick={() => setShow(s)}>
                {s === "all" ? "every level" : "leaves only"}
              </DropdownMenuCheckboxItem>
            ))}
          </DropdownMenuContent>
        </DropdownMenu>
        <DropdownMenu>
          <DropdownMenuTrigger render={<BarButton icon="settings-gear" label="Columns" data-part="columns-menu" />} />
          <DropdownMenuContent>
            {COLUMNS.map((c) => (
              <DropdownMenuCheckboxItem key={c.key} checked={!kept.hidden.includes(c.key)} disabled={!c.hideable} data-column={c.key} onClick={() => c.hideable && toggleColumn(c.key)}>
                {c.label}
              </DropdownMenuCheckboxItem>
            ))}
            <DropdownMenuSeparator />
            <DropdownMenuItem onClick={() => tree && request("copyText", { text: textOf(items) }).catch(() => {})}>Copy as Text</DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      <div role="row" data-part="heads" className="grid h-[24px] flex-none items-center gap-x-2 border-b border-b-border pr-2 pl-[6px] text-[11px] font-semibold text-muted-foreground" style={{ gridTemplateColumns: template }}>
        {shownColumns(hidden).map((c) => (
          <button key={c.key} type="button" role="columnheader" data-column={c.key} aria-sort={kept.sort?.by === c.key ? (kept.sort.desc ? "descending" : "ascending") : "none"} className="min-w-0 truncate text-left hover:text-foreground" onClick={() => setSort(nextSort(kept.sort, c.key))}>
            {c.label} {arrowOf(kept.sort, c.key)}
          </button>
        ))}
      </div>
      <div
        ref={scroller}
        role="grid"
        aria-label="Tasks"
        data-part="rows"
        className="relative min-h-0 flex-1 overflow-y-auto"
        onScroll={(e) => setTop(e.currentTarget.scrollTop)}
      >
        <div className="relative" style={{ height: items.length * ROW_H }}>
          {items.slice(start, end).map((item, k) => {
            const index = start + k;
            return item.kind === "head" ? (
              <div key={`head:${item.key}`} role="row" data-part="group-head" data-group-key={item.key} className="absolute right-0 left-0 flex items-center gap-2 border-b border-b-border bg-[color:var(--section-header-bg)] px-3 text-[11px] font-bold tracking-wide text-[color:var(--section-header-fg)] uppercase" style={{ top: index * ROW_H, height: ROW_H }}>
                <span>{item.title}</span>
                <span className="font-normal text-muted-foreground normal-case">{item.count}</span>
              </div>
            ) : (
              <ListRowView
                key={item.row.id}
                row={item.row}
                top={index * ROW_H}
                template={template}
                hidden={hidden}
                tree={tree}
                open={list.on != null || open.has(item.row.id)}
                selected={item.row.id === selected}
                cursor={item.row.id === cursor}
                onSelect={() => onSelect(item.row.id)}
                onToggle={() => setOpen(item.row.id, !open.has(item.row.id))}
                onZoom={() => onZoom(item.row.id)}
              />
            );
          })}
        </div>
      </div>
    </div>
  );
}

/** The rows on screen as plain text, for a message or a document (*Copy as Text*): the number, indented by its depth, and the line. */
function textOf(items: readonly Item[]): string {
  return items
    .flatMap((i) => (i.kind === "row" ? [`${"  ".repeat(i.row.depth)}${i.row.number ?? ""} ${i.row.line} · ${i.row.state}`.trim()] : [`${i.title} (${i.count})`]))
    .join("\n");
}
