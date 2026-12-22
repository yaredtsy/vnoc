import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";

import { BarButton } from "@/components/BarButton.tsx";
import { Codicon } from "@/components/Codicon.tsx";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu.tsx";
import { cn } from "@/lib/utils.ts";
import { on, post, request } from "../../host.ts";
import { useSession } from "../../state/session.ts";
import { selectedNode } from "../../task/codeNode.ts";
import { setTasksFolded, setTasksShare, useView } from "../../state/view.ts";
import { Splitter } from "../Splitter.tsx";
import { Legend } from "../../task/look/Legend.tsx";
import { rowShown } from "../../task/shown.ts";
import { TASK_ROW_H, TaskRow } from "../../task/look/TaskRow.tsx";
import { TaskFocusBar } from "./TaskFocusBar.tsx";
import type { Place } from "./drag.ts";
import { controlsOf, focusSteps, revealOf, taskKey, unfolded, visibleRows } from "./rows.ts";
import { DEFAULT_TASKS_SHARE, dragTasks, tasksShare } from "./split.ts";
import { TurnRowView } from "./TurnRowView.tsx";
import { type Filter, addTask, loadOnNode, moveTask, moveTo, openPage, restoreTask, selectTask, setFilter, setFocus, setOpen, useTasks } from "./store.ts";

/** What a row drew of its name, bar and right side, read from the page as laid out (`task/shown.ts`); none when the row is not on the page. */
const shownOf = (box: HTMLElement | null, id: string) => {
  const row = box?.querySelector(`[data-task="${id}"]`);
  return row ? rowShown(row) : null;
};

/**
 * The TASKS section (docs/29-tasks/screens/02 §2, build/05 TK22): under TOURS. Folded it says its name; open it is the tasks the core gave, each folded, and what is under one a level at a time.
 * It draws the core's rows (`TasksTree`) and nothing computed here: which rows are on screen is `rows.ts`'s, and a click is a request (`taskSelect`). With a focus, the window's one (`screens/02` §5), a bar
 * stands over the list (`TaskFocusBar`) and the core's rows are those under it, in every tab. It unfolds by itself the first time a plan appears, as the TOURS section does for a tour somebody else started.
 */
export function TasksSection() {
  const whole = useTasks((s) => s.tree);
  const onTree = useTasks((s) => s.onTree);
  const turn = useTasks((s) => s.turn);
  const filter = useTasks((s) => s.filter);
  const selected = useTasks((s) => s.selected);
  const held = useTasks((s) => s.open);
  const folded = useView((v) => v.tasksFolded);
  const share = useView((v) => v.tasksShare);
  const [cursor, setCursor] = useState(-1);
  // `?` in the head: the legend of the marks, open or not
  const [legendOpen, setLegend] = useState(false);
  // a width the suite holds the section at; none in use
  const [heldWidth, setHeldWidth] = useState<number | null>(null);
  const [heldRow, setHeldRow] = useState<string | null>(null);
  const box = useRef<HTMLDivElement>(null);
  const section = useRef<HTMLElement>(null);
  const dragFrom = useRef(0);
  // a row being dragged, and where a drop on the row under it would go (TK24a)
  const [dragging, setDragging] = useState<string | null>(null);
  const [over, setOver] = useState<{ id: string; place: Place } | null>(null);
  // **On the selected node** (`screens/02` §8): the filter follows the selection while it is on; the core says which tasks touch it, how, and which parents stand above them
  const selection = useSession((s) => selectedNode(s));
  const onNode = filter === "node";
  useEffect(() => loadOnNode(onNode ? selection : null), [onNode, selection]);
  // what the answer is about is the node it was asked for: a tree about the node that was selected before is not drawn under the new one
  const about = onNode && onTree !== null && onTree.node === selection ? onTree.tree : null;
  const tree = onNode ? about : whole;
  // an answer about a node is all unfolded, but what you folded
  const [shut, setShut] = useState<ReadonlySet<string>>(new Set());
  const open = useMemo(() => (onNode && tree ? unfolded(tree.rows, shut) : held), [onNode, tree, shut, held]);
  const setOpenRow = (id: string, to: boolean) =>
    onNode
      ? setShut((was) => {
          const next = new Set(was);
          if (to) next.delete(id);
          else next.add(id);
          return next;
        })
      : setOpen(id, to);
  const rows = useMemo(() => (tree ? visibleRows(tree.rows, open) : []), [tree, open]);
  // the focus the bar is drawn from: the whole tree's answer, so it is there in every tab
  const focused = whole !== null && whole.store && whole.focus !== null ? whole : null;
  // another focus is another list: the cursor starts over
  useEffect(() => setCursor(-1), [whole?.focus]);

  // rows the page sees for the first time (a plan that appears, or one that was there when the page started) unfold the section: somebody wrote them, and they are what is wanted. After that the fold is yours
  const had = useRef(false);
  useEffect(() => {
    if (whole === null) return;
    const now = whole.rows.length > 0 || whole.focus !== null;
    if (now && !had.current) setTasksFolded(false);
    had.current = now;
  }, [whole]);

  const act = (index: number) => {
    const move = taskKey("Enter", index, rows, open, selected);
    if (move?.type === "select") selectTask(move.id);
    else if (move?.type === "zoom") setFocus(move.id);
  };
  const drop = () => {
    if (dragging !== null && over !== null && over.id !== dragging) moveTask(dragging, over.place, over.id);
    setDragging(null);
    setOver(null);
  };
  const key = (k: string): boolean => {
    const move = taskKey(k, cursor, rows, open, selected);
    if (!move) return false;
    if (move.type === "focus") setCursor(move.index);
    else if (move.type === "open") setOpenRow(move.id, true);
    else if (move.type === "shut") setOpenRow(move.id, false);
    else if (move.type === "add") addTask(move.id);
    else if (move.type === "moveTo") moveTo(move.id);
    else act(cursor);
    return true;
  };
  const latest = useRef({ key, rows });
  latest.current = { key, rows };

  // **one selection** (build/06 LOOK1): whatever selected a task, its parents are unfolded here and its row brought into view. Waits for the rows of the focus it now has
  const reveal = useTasks((s) => s.reveal);
  const focus = useTasks((s) => s.focus);
  const turnUnder = useTasks((s) => s.turnUnder);
  const [revealed, setRevealed] = useState(0);
  useEffect(() => {
    if (reveal === null) return;
    const step = revealOf(reveal, focus, filter, whole, turn === null ? null : { ids: turn.rows.map((r) => r.id), under: turnUnder }, selection, about);
    if (step.type === "wait") return;
    if (step.type === "all") return setFilter("all"); // and this runs again, on the list of all
    if (step.type === "show") {
      for (const id of step.above) setOpenRow(id, true);
      setRevealed((n) => n + 1);
    }
    useTasks.setState({ reveal: null });
  }, [reveal, focus, filter, whole, turn, turnUnder, selection, about]);

  // the selected row stays in view
  useLayoutEffect(() => {
    box.current?.querySelector<HTMLElement>("[aria-selected=true]")?.scrollIntoView({ block: "nearest" });
  }, [selected, folded, revealed]);

  // the extension's test suite cannot click in a webview: it sends the click
  useEffect(
    () =>
      on("viewCommand", ({ name, key: what }) => {
        if (name !== "tasksClick" || !what) return;
        const [kind, id] = [what.split(":")[0], what.slice(what.indexOf(":") + 1)];
        if (what === "legend") setLegend((was) => !was);
        else if (what === "fold") setTasksFolded(true);
        else if (what === "unfold") setTasksFolded(false);
        else if (kind === "filter") setFilter(id === "turn" ? "turn" : id === "node" ? "node" : "all");
        else if (what === "clearfilter") setFilter("all");
        else if (what === "newhere" && selection !== null) void request("newTaskHere", { key: selection }).catch(() => {});
        else if (kind === "turnrow") selectTask(id);
        else if (kind === "open") setOpenRow(id, true);
        else if (kind === "shut") setOpenRow(id, false);
        else if (kind === "row") selectTask(id);
        else if (kind === "key") box.current?.focus(), latest.current.key(id);
        // the suite's window has no focus, so the host's commands cannot move the sidebar's edge: `width:<px>` holds the section at that width (a width of nothing lets it go)
        else if (kind === "width") setHeldWidth(Number(id) > 0 ? Number(id) : null);
        // the suite cannot move a pointer: `hover:<id>` holds a row as hovered (its buttons show), `hover:` lets it go
        else if (kind === "hover") setHeldRow(id === "" ? null : id);
        // a click on `⌖` (only a row with something under it draws it), a step of the focus bar, `←`, `✕`, and a double-click on a row
        else if (kind === "focusrow" && tree?.rows.find((r) => r.id === id)?.has_children) setFocus(id);
        else if (kind === "crumb" && focused) setFocus(id === "all" ? null : id);
        else if (what === "focusup" && focused) setFocus(focusSteps(focused.project, focused.crumbs).at(-2)?.to ?? null);
        else if (what === "focusclear" && focused) setFocus(null);
        // ⊞, and a double-click on a row
        else if (what === "openpage" || kind === "dblclick") openPage();
        // a click on a control a row draws, and a drop: only where the row has the control (the core's `allows`); `drop:<id>:<place>:<target>`
        else if (kind === "add" && tree?.rows.find((r) => r.id === id)?.allows.add) addTask(id);
        else if (kind === "moveto" && tree?.rows.find((r) => r.id === id)?.allows.moves) moveTo(id);
        else if (kind === "drop") {
          const [moved, place, target] = id.split(":");
          if (tree?.rows.find((r) => r.id === moved)?.allows.moves) moveTask(moved, place as Place, target);
        } else if (what === "restore") restoreTask();
      }),
    [tree, selection, focused],
  );

  // the status bar's count was clicked (*Your turn*), or `▣ n` and **Tasks on This Node** were (the node is selected, and the list is the tasks on it)
  useEffect(
    () =>
      on("tasksShow", ({ filter: which }) => {
        setFilter(which);
        setTasksFolded(false);
      }),
    [],
  );

  const yourTurn = turn !== null && turn.store && turn.count > 0 ? turn.count : null;

  // the tree's width, as it is drawn: a row gives up its parts by it (`TaskRow`), and the suite reads what showed
  const [width, setWidth] = useState(0);
  useEffect(() => {
    const el = box.current;
    if (el === null) return;
    const watch = new ResizeObserver(() => setWidth(el.clientWidth));
    watch.observe(el);
    setWidth(el.clientWidth);
    return () => watch.disconnect();
  }, [folded]);

  // what the suite reads of what was drawn
  useEffect(() => {
    const row = box.current?.querySelector("[aria-selected=true]")?.getBoundingClientRect();
    const area = box.current?.getBoundingClientRect();
    post({
      type: "tasksDrawn",
      crumbs: folded || focused === null ? [] : focusSteps(focused.project, focused.crumbs).map((s) => s.label),
      folded,
      filter,
      on: about?.on?.words ?? null,
      yourTurn,
      turn: folded || filter !== "turn" || turn === null ? [] : turn.rows.map((r) => ({ id: r.id, number: r.number, mark: r.mark, line: r.line, about: r.about, waited: r.waited, button: r.buttons[0]?.label ?? "" })),
      count: folded ? 0 : rows.length,
      empty: filter === "turn" ? (turn !== null && turn.rows.length === 0 ? turn.message : null) : tree !== null && !tree.store ? tree.message : onNode ? (about?.on?.none ?? null) : (tree?.message ?? null),
      selected,
      inView: folded || !row || !area ? null : row.top >= area.top - 1 && row.bottom <= area.bottom + 1,
      dropped: tree !== null && tree.dropped > 0 ? `${tree.dropped} dropped` : null,
      legend: legendOpen && tree !== null ? tree.legend : null,
      rows: folded
        ? []
        : rows.map((r) => ({
            id: r.id,
            number: r.number,
            mark: r.mark,
            role: r.role,
            line: r.line,
            node: r.node?.address ?? null,
            bar: r.bar.map((p) => `${p.count} ${p.state}`),
            chips: r.chips.map((c) => `${c.mark} ${c.count}`),
            children: r.children ? { count: r.children.count, words: r.children.words } : null,
            right: r.right?.text ?? null,
            count: r.all !== null && r.done !== null ? `${r.done}/${r.all}` : null,
            dropped: r.dropped > 0 ? `${r.dropped} dropped` : null,
            depth: r.depth,
            open: r.has_children ? open.has(r.id) : null,
            selected: r.id === selected,
            controls: controlsOf(r),
            touch: r.touch?.words ?? null,
            shown: shownOf(box.current, r.id),
          })),
      width,
    });
  }, [tree, rows, open, folded, selected, filter, about, turn, yourTurn, legendOpen, width, heldRow, focused, revealed]);

  return (
    <section ref={section} aria-label="Tasks" data-section="tasks" className={cn("relative flex min-h-0 flex-none flex-col border-t border-t-border", !folded && "min-h-[112px] max-h-[calc(100%-112px)]")} style={{ ...(folded ? {} : { height: `${share * 100}%` }), ...(heldWidth === null ? {} : { width: heldWidth, flexShrink: 0 }) }}>
      {/* the splitter between what is above and the section: drag it, double-click for the default; its size is kept per window */}
      {!folded && (
        <Splitter
          onStart={() => (dragFrom.current = section.current?.offsetHeight ?? 0)}
          onMove={(dy) => {
            const total = section.current?.parentElement?.clientHeight ?? 0;
            if (section.current && total > 0) section.current.style.height = `${dragTasks(total, dragFrom.current, dy)}px`;
          }}
          onEnd={(dy) => {
            const total = section.current?.parentElement?.clientHeight ?? 0;
            if (total > 0) setTasksShare(tasksShare(total, dragTasks(total, dragFrom.current, dy)));
          }}
          onReset={() => setTasksShare(DEFAULT_TASKS_SHARE)}
        />
      )}
      <div className="flex h-[22px] flex-none items-center gap-1 bg-[color:var(--section-header-bg)] pr-1 pl-1 text-[11px] font-bold tracking-wide text-[color:var(--section-header-fg)] uppercase">
        <button type="button" data-part="header" className="flex min-w-0 flex-1 items-center gap-0.5 text-left uppercase" aria-expanded={!folded} onClick={() => setTasksFolded(!folded)}>
          <Codicon name={folded ? "chevron-right" : "chevron-down"} className="text-[16px]" />
          <span>Tasks</span>
          {yourTurn !== null && (
            <span data-part="count-turn" title={`${yourTurn} waiting for you`} className="ml-1.5 rounded-full bg-[color:var(--card-badge-bg)] px-1.5 text-[10px] font-normal text-[color:var(--card-badge-fg)] normal-case">
              {yourTurn}
            </span>
          )}
        </button>
        {/* `⊞`: the Tasks page, an editor tab (screens/02 §5) */}
        <BarButton icon="layout" label="Open Tasks" data-part="open-page" className="size-[18px] normal-case" onClick={() => openPage()} />
        {/* `?`: the marks and the roles with their words (screens/02 §4) */}
        <BarButton icon="question" label="What the marks mean" data-part="legend-button" aria-pressed={legendOpen} className="size-[18px] normal-case" onClick={() => setLegend((was) => !was)} />
        {/* the section's menu (TK24a): a deleted plan comes back from the trash */}
        <DropdownMenu>
          <DropdownMenuTrigger render={<BarButton icon="ellipsis" label="More Task Actions" data-part="more" className="size-[18px] normal-case" />} />
          <DropdownMenuContent>
            <DropdownMenuItem data-part="restore" onClick={restoreTask}>
              Restore a deleted plan…
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      {legendOpen && tree !== null && <Legend legend={tree.legend} />}
      {/* the focus, above the tabs: they are about what is under it */}
      {!folded && focused !== null && <TaskFocusBar project={focused.project} crumbs={focused.crumbs} onJump={setFocus} />}
      {/* the two lists: every task, or what waits for you (build/01 §6, TK22 and TK24) */}
      {!folded && (
        <div role="tablist" aria-label="Show" data-part="filter" className="flex h-[22px] flex-none items-center gap-2.5 border-b border-b-border px-3 text-[12px]">
          {(["all", "node", "turn"] as const satisfies readonly Filter[]).map((name) => (
            <button
              key={name}
              type="button"
              role="tab"
              data-filter={name}
              aria-selected={filter === name}
              title={name === "node" ? "On the selected node" : undefined}
              className={cn("-mb-px whitespace-nowrap border-b-2 px-0.5 pb-0.5", filter === name ? "border-b-[color:var(--ring)] font-semibold text-foreground" : "border-b-transparent text-muted-foreground hover:text-foreground")}
              onClick={() => setFilter(name)}
            >
              {name === "all" ? "All" : name === "node" ? "On node" : "Your turn"}
            </button>
          ))}
        </div>
      )}
      {/* what the list is filtered by, and one click clears it: `On blog/feed.py::rank_posts ✕` (a filter you forgot looks like missing tasks) */}
      {!folded && onNode && (
        <div data-part="on-node" className="flex h-[22px] flex-none items-center gap-1 border-b border-b-border px-3 text-[12px]">
          {selection === null ? (
            <span className="min-w-0 flex-1 truncate text-muted-foreground">Select a node to see its tasks</span>
          ) : (
            <span data-part="on-words" title={about?.on?.node ?? selection} className="min-w-0 flex-1 truncate font-[family-name:var(--editor-font)] text-[11px]">
              {about?.on?.words ?? ""}
            </span>
          )}
          <BarButton icon="close" label="Show all tasks" data-part="clear-filter" className="size-[18px] flex-none" onClick={() => setFilter("all")} />
        </div>
      )}
      {!folded && (
        <div
          ref={box}
          role="tree"
          tabIndex={0}
          aria-label="Tasks"
          aria-activedescendant={cursor >= 0 && cursor < rows.length ? `tasks-row-${cursor}` : undefined}
          className="group min-h-0 flex-1 overflow-y-auto outline-none"
          onKeyDown={(e) => {
            if (e.altKey || e.ctrlKey || e.metaKey) return;
            if (key(e.key)) {
              e.preventDefault();
              e.stopPropagation();
            }
          }}
        >
          {filter === "turn" ? (
            turn === null ? null : turn.rows.length === 0 ? (
              <p data-part="empty" className="px-3 py-2 text-[12px] text-muted-foreground">
                {turn.message}
              </p>
            ) : (
              <div role="list" aria-label="Your turn">
                {turn.rows.map((r) => (
                  <TurnRowView key={`${r.id}:${r.kind}:${r.since}:${r.buttons[0]?.verb}`} row={r} selected={r.id === selected} onClick={() => selectTask(r.id)} />
                ))}
              </div>
            )
          ) : tree === null ? null : !tree.store ? (
            <p data-part="empty" className="px-3 py-2 text-[12px] text-muted-foreground">
              {tree.message}
            </p>
          ) : onNode && tree.on?.none ? (
            <div data-part="empty" className="px-3 py-2 text-[12px] text-muted-foreground">
              <p>{tree.on.none}</p>
              <button type="button" data-part="new-here" className="mt-1 rounded-sm px-1 text-foreground hover:bg-toolbar-hover" onClick={() => selection !== null && void request("newTaskHere", { key: selection }).catch(() => {})}>
                New Task Here…
              </button>
            </div>
          ) : (
            <>
              {!onNode && tree.message !== null && (
                <p data-part="empty" className="px-3 py-2 text-[12px] text-muted-foreground">
                  {tree.message}
                </p>
              )}
              {rows.map((r, i) => (
                <TaskRow
                  key={r.id}
                  face={r}
                  kind={r.kind}
                  inTree={{ depth: r.depth, hasChildren: r.has_children, open: open.has(r.id), onToggle: () => setOpenRow(r.id, !open.has(r.id)) }}
                  second={r.touch ? <span data-part="touch" title={`touches ${r.touch.node}`} className="truncate text-[11px] text-muted-foreground">{r.touch.words}</span> : undefined}
                  domId={`tasks-row-${i}`}
                  selected={r.id === selected}
                  focused={cursor === i}
                  onClick={() => {
                    setCursor(i);
                    selectTask(r.id);
                  }}
                  onDoubleClick={openPage}
                  actions={{ onAdd: () => addTask(r.id), onMoveTo: () => moveTo(r.id), add: r.allows.add, moves: r.allows.moves, onFocus: () => setFocus(r.id), held: r.id === heldRow }}
                  drag={{
                    active: dragging !== null && dragging !== r.id,
                    mark: dragging !== null && over?.id === r.id ? over.place : null,
                    moves: r.allows.moves,
                    takesChild: r.allows.add,
                    onStart: () => setDragging(r.id),
                    onOver: (place) => setOver((was) => (was?.id === r.id && was.place === place ? was : { id: r.id, place })),
                    onDrop: drop,
                    onEnd: () => (setDragging(null), setOver(null)),
                  }}
                />
              ))}
              {tree.dropped > 0 && (
                <p data-part="dropped-units" className="px-3 py-1 text-[11px] text-muted-foreground" style={{ minHeight: TASK_ROW_H }}>
                  {tree.dropped} dropped
                </p>
              )}
              {tree.problems.map((p) => (
                <p key={p} data-part="problem" className="px-3 py-1 text-[11px] text-[color:var(--vscode-editorWarning-foreground,#cca700)]">
                  {p}
                </p>
              ))}
            </>
          )}
        </div>
      )}
    </section>
  );
}
