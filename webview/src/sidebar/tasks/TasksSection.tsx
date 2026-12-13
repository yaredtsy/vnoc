import { useEffect, useMemo, useRef, useState } from "react";

import { Codicon } from "@/components/Codicon.tsx";
import { cn } from "@/lib/utils.ts";
import { on, post } from "../../host.ts";
import { setTasksFolded, setTasksShare, useView } from "../../state/view.ts";
import { Splitter } from "../Splitter.tsx";
import { TASK_ROW_H, TaskRowView } from "./TaskRowView.tsx";
import { taskKey, visibleRows } from "./rows.ts";
import { DEFAULT_TASKS_SHARE, dragTasks, tasksShare } from "./split.ts";
import { TurnRowView } from "./TurnRowView.tsx";
import { type Filter, selectTask, setFilter, setOpen, useTasks } from "./store.ts";

/**
 * The TASKS section (docs/29-tasks/screens/02 §2, build/05 TK22): under TOURS. Folded it says its name; open it is the units the core gave, each folded, and what is under one a level at a time.
 * It draws the core's rows (`TasksTree`) and nothing computed here: which rows are on screen is `rows.ts`'s, and a click is a request (`taskSelect`). It unfolds by itself the first time a
 * plan appears, as the TOURS section does for a tour somebody else started.
 */
export function TasksSection() {
  const tree = useTasks((s) => s.tree);
  const turn = useTasks((s) => s.turn);
  const filter = useTasks((s) => s.filter);
  const selected = useTasks((s) => s.selected);
  const open = useTasks((s) => s.open);
  const folded = useView((v) => v.tasksFolded);
  const share = useView((v) => v.tasksShare);
  const [cursor, setCursor] = useState(-1);
  const box = useRef<HTMLDivElement>(null);
  const section = useRef<HTMLElement>(null);
  const dragFrom = useRef(0);
  const rows = useMemo(() => (tree ? visibleRows(tree.rows, open) : []), [tree, open]);

  // rows the page sees for the first time (a plan that appears, or one that was there when the page started) unfold the section: somebody wrote them, and they are what is wanted. After that the fold is yours
  const had = useRef(false);
  useEffect(() => {
    if (tree === null) return;
    const now = tree.rows.length > 0;
    if (now && !had.current) setTasksFolded(false);
    had.current = now;
  }, [tree]);

  const act = (index: number) => {
    const move = taskKey("Enter", index, rows, open);
    if (move?.type === "select") selectTask(move.id);
  };
  const key = (k: string): boolean => {
    const move = taskKey(k, cursor, rows, open);
    if (!move) return false;
    if (move.type === "focus") setCursor(move.index);
    else if (move.type === "open") setOpen(move.id, true);
    else if (move.type === "shut") setOpen(move.id, false);
    else act(cursor);
    return true;
  };
  const latest = useRef({ key, rows });
  latest.current = { key, rows };

  // the selected row stays in view
  useEffect(() => {
    box.current?.querySelector<HTMLElement>("[aria-selected=true]")?.scrollIntoView({ block: "nearest" });
  }, [selected, folded]);

  // the extension's test suite cannot click in a webview: it sends the click
  useEffect(
    () =>
      on("viewCommand", ({ name, key: what }) => {
        if (name !== "tasksClick" || !what) return;
        const [kind, id] = [what.split(":")[0], what.slice(what.indexOf(":") + 1)];
        if (what === "fold") setTasksFolded(true);
        else if (what === "unfold") setTasksFolded(false);
        else if (kind === "filter") setFilter(id === "turn" ? "turn" : "all");
        else if (kind === "turnrow") selectTask(id);
        else if (kind === "open") setOpen(id, true);
        else if (kind === "shut") setOpen(id, false);
        else if (kind === "row") selectTask(id);
        else if (kind === "key") box.current?.focus(), latest.current.key(id);
      }),
    [],
  );

  // the status bar's count was clicked: the section shows *Your turn*
  useEffect(
    () =>
      on("tasksShow", () => {
        setFilter("turn");
        setTasksFolded(false);
      }),
    [],
  );

  const yourTurn = turn !== null && turn.store && turn.count > 0 ? turn.count : null;

  // what the suite reads of what was drawn
  useEffect(() => {
    post({
      type: "tasksDrawn",
      folded,
      filter,
      yourTurn,
      turn: folded || filter !== "turn" || turn === null ? [] : turn.rows.map((r) => ({ id: r.id, number: r.number, mark: r.mark, line: r.line, about: r.about, waited: r.waited, button: r.buttons[0]?.label ?? "" })),
      count: folded ? 0 : rows.length,
      empty: filter === "turn" ? (turn !== null && turn.rows.length === 0 ? turn.message : null) : tree !== null && !tree.store ? tree.message : null,
      selected,
      dropped: tree !== null && tree.dropped > 0 ? `${tree.dropped} dropped` : null,
      rows: folded
        ? []
        : rows.map((r) => ({
            id: r.id,
            number: r.number,
            mark: r.mark,
            role: r.role,
            line: r.line,
            right: r.right?.text ?? null,
            count: r.all !== null && r.done !== null ? `${r.done}/${r.all}` : null,
            dropped: r.dropped > 0 ? `${r.dropped} dropped` : null,
            depth: r.depth,
            open: r.has_children ? open.has(r.id) : null,
            selected: r.id === selected,
          })),
    });
  }, [tree, rows, open, folded, selected, filter, turn, yourTurn]);

  return (
    <section ref={section} aria-label="Tasks" data-section="tasks" className={cn("relative flex min-h-0 flex-none flex-col border-t border-t-border", !folded && "min-h-[112px] max-h-[calc(100%-112px)]")} style={folded ? undefined : { height: `${share * 100}%` }}>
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
      </div>
      {/* the two lists: every unit, or what waits for you (build/01 §6, TK22 and TK24) */}
      {!folded && (
        <div role="tablist" aria-label="Show" data-part="filter" className="flex h-[22px] flex-none items-center gap-3 border-b border-b-border px-3 text-[12px]">
          {(["all", "turn"] as const satisfies readonly Filter[]).map((name) => (
            <button
              key={name}
              type="button"
              role="tab"
              data-filter={name}
              aria-selected={filter === name}
              className={cn("-mb-px border-b-2 px-0.5 pb-0.5", filter === name ? "border-b-[color:var(--ring)] font-semibold text-foreground" : "border-b-transparent text-muted-foreground hover:text-foreground")}
              onClick={() => setFilter(name)}
            >
              {name === "all" ? "All" : "Your turn"}
            </button>
          ))}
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
                  <TurnRowView key={`${r.id}:${r.kind}:${r.since}`} row={r} selected={r.id === selected} onClick={() => selectTask(r.id)} />
                ))}
              </div>
            )
          ) : tree === null ? null : !tree.store ? (
            <p data-part="empty" className="px-3 py-2 text-[12px] text-muted-foreground">
              {tree.message}
            </p>
          ) : (
            <>
              {rows.map((r, i) => (
                <TaskRowView
                  key={r.id}
                  row={r}
                  domId={`tasks-row-${i}`}
                  open={open.has(r.id)}
                  selected={r.id === selected}
                  focused={cursor === i}
                  onClick={() => {
                    setCursor(i);
                    selectTask(r.id);
                  }}
                  onToggle={() => setOpen(r.id, !open.has(r.id))}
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
