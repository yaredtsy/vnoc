import { useEffect, useMemo, useRef, useState } from "react";

import { BarButton } from "@/components/BarButton.tsx";
import { Button } from "@/components/ui/button.tsx";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu.tsx";
import { cn } from "@/lib/utils.ts";
import type { TasksFrame } from "@vnoc/shared/tasks.ts";
import { on, post, request } from "../host.ts";
import { doButton, moveTask, selectTask, useTasks } from "../sidebar/tasks/store.ts";
import { useSession } from "../state/session.ts";
import { focusedNode, selectedNode } from "../task/codeNode.ts";
import { ChildCount } from "../task/look/ChildCount.tsx";
import { Legend } from "../task/look/Legend.tsx";
import { TaskPanel } from "../task/TaskPanel.tsx";
import { blocksOf, viewerOf } from "../task/blocks.ts";
import { reopenPanel, useTaskPanel } from "../task/store.ts";
import { BacklogView } from "./backlog/BacklogView.tsx";
import { drawnBacklog } from "./backlog/drawn.ts";
import { BoardView } from "./board/BoardView.tsx";
import { drawnBoard } from "./board/drawn.ts";
import { type Item, isTree, itemsOf, pageKey, rowsOf } from "./items.ts";
import { ListView } from "./ListView.tsx";
import { drawnOrder } from "./order/drawn.ts";
import { OrderView } from "./order/OrderView.tsx";
import { drawnOverview } from "./overview/drawn.ts";
import { OverviewView } from "./overview/OverviewView.tsx";
import { drawnOf } from "./report.ts";
import { askForSearch, chainLeaf, frameOf, holdWidth, loadList, pickArrow, setBoardShow, setHelp, setHovered, setCopied, setCursor, setCode, setFocus, setGroup, setHidden, setLegend, setOpen, setAllLanes, setPanelWidth, setProblemsOpen, setSearch, setShow, setSort, setTurnOpen, setView, showDrafts, toggleColumn, toggleLane, up, usePage } from "./store.ts";
import { nextSort } from "./columns.ts";
import { PanelResize } from "./PanelResize.tsx";
import { panelWidthOf } from "./panelWidth.ts";
import { windowOf } from "./window.ts";
import { YourTurn } from "./YourTurn.tsx";

/** The bar of views, in order, with their words: `1` to `5` are these (`screens/02` §5). */
const VIEWS = { overview: "Overview", list: "List", board: "Board", order: "Order", backlog: "Backlog" } as const;

/** The page's width under which its panel goes under the rows (screens/02 §9). */
const NARROW = 900;

/**
 * **The Tasks page** (docs/29-tasks/screens/02 §5): an editor tab. The bar of views (the Overview, then the List: a view that is not built is not on the bar), the line of the focus (`[←]`, the crumbs, search, *Your turn*, `?`, `+`),
 * the view, and the panel of the selected task on its right (under the view when the page is narrow). It draws what the core gave (`vnoc/tasksOverview`, `vnoc/tasksList`) and holds the page's own state (the view, the focus, the sort,
 * the folds), which is kept for the workspace.
 */
export function TasksPage() {
  const { kept, search, list, overview, order, backlog, board, hovered, picked, chained, help, copied, turnOpen, legendOpen, cursor, heldWidth, searchAsk, problemsOpen } = usePage();
  const view = kept.view;
  const frame = frameOf({ kept, list, overview, order, backlog, board });
  const selected = useTasks((s) => s.selected);
  const turn = useTasks((s) => s.turn);
  // the code the views follow (`code ▾`): the canvas's focus, or the selected node
  const haveNode = useSession((s) => selectedNode(s) !== null);
  const haveFocus = useSession((s) => focusedNode(s) !== null);
  const panelAnswer = useTaskPanel((s) => s.answer);
  const dismissed = useTaskPanel((s) => s.dismissed);
  // the panel's waits, drawn grouped or in a line and with some groups open: the report of the blocks is made again when they change
  const waitsMode = useTaskPanel((s) => s.waitsMode);
  const waitsOpen = useTaskPanel((s) => s.waitsOpen);
  const [wide, setWide] = useState(typeof window === "undefined" ? 1200 : window.innerWidth);
  const scroller = useRef<HTMLDivElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const searchBox = useRef<HTMLInputElement>(null);
  const [top, setTop] = useState(0);
  // for the suite: the page held to a height (the window it stands for), and a box that was scrolled (the report is made again)
  const [heldHeight, setHeldHeight] = useState<number | null>(null);
  // the panel as wide as its edge is being dragged now (none: the width that was kept)
  const [live, setLive] = useState<number | null>(null);
  const [boxMoved, setBoxMoved] = useState(0);
  const [height, setHeight] = useState(480);
  const open = useMemo(() => new Set(kept.open), [kept.open]);
  const searching = search.trim() !== "";
  // a search and a filter on a node (`code ▾`) show what they found with its parents above it, all unfolded: its place is what the parents say
  const unfolded = searching || (list?.on ?? null) !== null;
  const items: Item[] = useMemo(() => (list && list.store ? itemsOf(list, open, unfolded) : []), [list, open, unfolded]);
  const rows = useMemo(() => rowsOf(items), [items]);
  const tree = list !== null && isTree(list);
  const width = heldWidth ?? wide;
  const narrow = width < NARROW;
  const panelShown = selected !== null && dismissed !== selected;
  // the panel beside the views: the width kept for the window, held where the List keeps its room; the width of the drag while it lasts
  const panelPx = live ?? panelWidthOf(kept.panel, width);

  useEffect(() => {
    const measure = () => setWide(window.innerWidth);
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  }, []);
  // the rows' scroll box, as laid out, for what the page tells the suite it drew
  useEffect(() => {
    const el = scroller.current;
    if (!el) return;
    const read = () => (setTop(el.scrollTop), setHeight(el.clientHeight));
    read();
    el.addEventListener("scroll", read);
    const watch = new ResizeObserver(read);
    watch.observe(el);
    return () => (el.removeEventListener("scroll", read), watch.disconnect());
  }, [list?.store, items.length === 0]);
  useEffect(() => void (searchAsk > 0 && searchBox.current?.focus()), [searchAsk]);
  // every time on the page is said as how long ago, which moves with the clock while the store does not: the view is asked again once a minute
  useEffect(() => {
    const again = setInterval(loadList, 60_000);
    return () => clearInterval(again);
  }, []);

  const select = (id: string) => {
    setCursor(id);
    reopenPanel();
    selectTask(id);
  };
  const zoom = (id: string) => setFocus(id);
  /** *Plan it ▶*: the core's line for the idea goes to the clipboard (`id`, with the Backlog the page has: the line is the row's own) */
  const planIt = (id: string, from: typeof backlog, line?: string) => {
    const text = line ?? from?.lists.flatMap((l) => l.sections).flatMap((s) => s.rows).find((r) => r.id === id)?.plan_it ?? null;
    if (text === null) return;
    void request("copyText", { text }).then(
      () => setCopied(text),
      () => {},
    );
  };
  const doKey = (key: string): boolean => {
    const at = cursor === null ? -1 : rows.findIndex((r) => r.id === cursor);
    const action = pageKey(key, rows, at, selected, open, tree);
    if (action === null) return false;
    switch (action.type) {
      case "focusRow":
        setCursor(action.id);
        break;
      case "open":
        setOpen(action.id, true);
        break;
      case "shut":
        setOpen(action.id, false);
        break;
      case "select":
        select(action.id);
        break;
      case "zoom":
        zoom(action.id);
        break;
      case "up":
        up();
        break;
      case "search":
        askForSearch();
        break;
      case "turn":
        setTurnOpen(!turnOpen);
        break;
      case "legend":
        setLegend(!legendOpen);
        break;
      case "view":
        setView(action.view);
        break;
      case "escape":
        if (turnOpen) setTurnOpen(false);
        else if (legendOpen) setLegend(false);
        else if (searching) setSearch("");
        else useTaskPanel.setState((s) => ({ dismissed: s.selected }));
        break;
    }
    return true;
  };

  // the extension's test suite cannot click in a webview: it sends the click
  const latest = useRef({ rows, items, list, frame, doKey, turnOpen, legendOpen, problemsOpen, selected, turn, backlog, order, width });
  latest.current = { rows, items, list, frame, doKey, turnOpen, legendOpen, problemsOpen, selected, turn, backlog, order, width };
  useEffect(
    () =>
      on("viewCommand", ({ name, key }) => {
        if (name !== "tasksPageClick" || !key) return;
        const now = latest.current;
        const [verb, ...rest] = key.split(":");
        const arg = rest.join(":");
        switch (verb) {
          case "row":
            return select(arg);
          case "open":
            return setOpen(arg, true);
          case "shut":
            return setOpen(arg, false);
          case "focus":
            return setFocus(arg === "" ? null : arg);
          case "up":
            return up();
          case "sort": {
            const kept = usePage.getState().kept;
            return setSort(nextSort(kept.sort, arg));
          }
          case "group":
            return setGroup(arg);
          case "show":
            return setShow(arg === "leaves" ? "leaves" : "all");
          case "search":
            return setSearch(arg);
          case "turn":
            return setTurnOpen(!now.turnOpen);
          case "look":
            return (select(arg), setTurnOpen(false));
          case "hide":
            return toggleColumn(arg);
          case "columns":
            return setHidden(arg === "" ? [] : arg.split(","));
          case "legend":
            return setLegend(!now.legendOpen);
          case "problems":
            return setProblemsOpen(!now.problemsOpen);
          case "panel":
            return arg === "close" ? useTaskPanel.setState((s) => ({ dismissed: s.selected })) : undefined;
          case "scroll":
            if (scroller.current) scroller.current.scrollTop = Number(arg);
            return;
          case "width":
            return holdWidth(arg === "" ? null : Number(arg));
          case "panelwidth":
            // the panel dragged to this width, as the bar keeps it when it lets go
            return setPanelWidth(panelWidthOf(Number(arg), now.width));
          case "height":
            return setHeldHeight(arg === "" ? null : Number(arg));
          case "key":
            return void now.doKey(arg);
          case "view":
            return setView(arg === "list" || arg === "board" || arg === "order" || arg === "backlog" ? arg : "overview");
          case "boardshow":
            // `boardshow:cards` · `boardshow:leaves`: `cards · leaves` in the Board's head
            return setBoardShow(arg === "leaves" ? "leaves" : "cards");
          case "hover":
            // `hover:<id>` holds a card of the Board as hovered (the suite cannot move a pointer): the cards it meets are lit; `hover:` lets it go
            return setHovered(arg === "" ? null : arg);
          case "arrow": {
            // `arrow:<from>:<to>`: a click on an arrow of the Order; `arrow:` with nothing clears it
            const [from, to] = arg.split(":");
            return pickArrow(from && to ? { from, to } : null);
          }
          case "lane": {
            // `lane:<id>`: a click on a lane's ▸ ▾ in the Order (the lane as the page drew it says whether it is open now)
            const lane = now.order?.lanes.find((l) => l.id === arg);
            if (lane) toggleLane(lane.id, lane.open);
            return;
          }
          case "lanes":
            // `lanes:open` · `lanes:fold`: *open all* · *fold all*
            return setAllLanes(arg === "open" ? "open" : "fold");
          case "chain": {
            // `chain:<leaf>`: a click on a leaf of the Order (selects it and brings its chain to the front; again, or `chain:` with nothing, puts all back)
            if (arg !== "") select(arg);
            return chainLeaf(arg === "" ? null : arg);
          }
          case "help":
            // `help:<part>`: a click on the `?` of an Overview box (the names the page's boxes carry: `your-turn`, `due`, `work`, `next-up`, `stuck`, `busy`, `lately`, `documents`)
            return document.querySelector<HTMLElement>(`[data-overview="${CSS.escape(arg)}"] [data-part=box-help]`)?.click();
          case "esc":
            // the Escape key, as the page hears it
            return void window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
          case "approve":
            // `approve:<id>`: a click on *Approve* of the Board's proposed line (the host's button, as the panel's is)
            return document.querySelector<HTMLElement>(`[data-proposed="${CSS.escape(arg)}"] [data-part=approve]`)?.click();
          case "plan":
            return planIt(arg, now.backlog);
          case "idea":
            return void request("taskAddIdea", { id: arg }).catch(() => {});
          case "moveidea": {
            // `moveidea:<id>:<before|after>:<target>`: the drop of a drag
            const [id, place, target] = arg.split(":");
            if (id && target && (place === "before" || place === "after")) moveTask(id, place, target);
            return;
          }
          case "code":
            return setCode(arg === "focus" || arg === "node" ? arg : "all");
          case "drafts":
            return showDrafts(arg === "list" ? "list" : "backlog");
          case "boxscroll": {
            // `boxscroll:<part>:<px>`: a long box scrolled by itself, as a wheel over it would
            const [part, px] = arg.split(":");
            const body = box.current?.querySelector(`[data-overview="${part}"] [data-part=box-body]`);
            if (body) body.scrollTop = Number(px);
            return requestAnimationFrame(() => setBoxMoved((n) => n + 1));
          }
          case "add":
            return void request("taskAdd", { id: now.selected ?? now.frame?.top ?? "" }).catch(() => {});
        }
      }),
    [],
  );

  // what the suite reads of the page: what was drawn, in its words
  const { start, end } = windowOf(items.length, top, height);
  const drawn = useMemo(() => rowsOf(items.slice(start, end)), [items, start, end]);
  const panelHead = panelShown && panelAnswer?.task ? `${panelAnswer.task.row.number ?? ""} ${panelAnswer.task.row.line}`.trim() : null;
  // for the suite: a new width is laid out a frame after it is set (under reduced motion every property has a 0.01 ms transition, `style.css`), so the report is made again when the panel's box changes
  useEffect(() => {
    const panelBox = box.current?.querySelector("[data-part=task-panel]");
    if (!panelBox) return;
    const watch = new ResizeObserver(() => setBoxMoved((n) => n + 1));
    watch.observe(panelBox);
    return () => watch.disconnect();
  }, [panelShown, narrow]);
  useEffect(() => {
    // the blocks of the panel as laid out (it is in this page, and has been drawn by now)
    const panelBox = box.current?.querySelector("[data-part=task-panel]");
    post(drawnOf({ kept, search, list, frame, overview: view === "overview" && overview !== null ? drawnOverview(box.current) : null, order: view === "order" && order !== null ? drawnOrder(box.current, picked, chained) : null, backlog: view === "backlog" && backlog !== null ? drawnBacklog(box.current, copied) : null, board: view === "board" && board !== null ? drawnBoard(box.current, hovered) : null, items, drawn, turnOpen, turnCount: turn?.count ?? null, selected, panel: panelShown ? selected : null, panelHead, panelWidth: panelShown && panelBox && !narrow ? Math.round(panelBox.getBoundingClientRect().width) : null, panelViewer: panelShown && panelBox ? viewerOf(panelBox) : null, panelBlocks: panelShown && panelBox ? blocksOf(panelBox) : [], open, narrow, legend: legendOpen }));
  }, [kept, search, list, overview, order, backlog, board, hovered, picked, chained, help, copied, view, frame, items, drawn, turnOpen, turn, selected, panelShown, panelHead, panelAnswer, open, narrow, legendOpen, heldHeight, boxMoved, waitsMode, waitsOpen, panelPx]);

  const crumbs = frame?.crumbs.filter((c) => !c.project) ?? [];
  const yours = turn?.count ?? 0;
  return (
    <div
      ref={box}
      data-part="tasks-page"
      tabIndex={-1}
      className="relative flex h-screen min-w-0 flex-col bg-background text-foreground outline-none"
      style={heldWidth === null && heldHeight === null ? undefined : { width: heldWidth ?? undefined, height: heldHeight ?? undefined }}
      onKeyDown={(e) => {
        if (e.altKey || e.ctrlKey || e.metaKey) return;
        const inField = (e.target as HTMLElement).closest("input, textarea, [contenteditable]");
        if (inField) {
          if (e.key === "Escape") {
            e.preventDefault();
            (e.target as HTMLElement).blur();
            if (searching) setSearch("");
          }
          return;
        }
        if (doKey(e.key)) e.preventDefault();
      }}
    >
      {/* the views, in the order of the bar: the Overview, the List, the Board, the Order, the Backlog (`1` to `5`). A view that is not built is not on the bar */}
      <div role="tablist" aria-label="Views" data-part="views" className="flex h-[26px] flex-none items-end gap-3 border-b border-b-border px-3 text-[12px]">
        {(["overview", "list", "board", "order", "backlog"] as const).map((v) => (
          <button key={v} type="button" role="tab" aria-selected={view === v} data-view={v} className={cn("-mb-px border-b-2 px-0.5 pb-0.5", view === v ? "border-b-[color:var(--ring)] font-semibold text-foreground" : "border-b-transparent text-muted-foreground hover:text-foreground")} onClick={() => setView(v)}>
            {VIEWS[v]}
          </button>
        ))}
      </div>
      <div className="relative flex h-[30px] flex-none items-center gap-1.5 border-b border-b-border px-2 text-[12px]" data-part="nav">
        {/* at the top: the project's name as a title, no `←` and no path; focused: `[←] Miniblog › 1 Add likes`, the name the way back (screens/02 §5, *the focus*) */}
        {frame !== null && frame.focus !== null && <BarButton icon="arrow-left" label="Up one level" data-part="up" onClick={up} />}
        <nav aria-label="Focus" data-part="crumbs" className="flex min-w-0 items-center gap-1 overflow-hidden whitespace-nowrap">
          {frame === null ? null : frame.focus === null ? (
            <>
              <span data-part="title" data-title className="min-w-0 truncate font-semibold">
                {frame.project}
              </span>
              {frame.project_children != null && <ChildCount of={frame.project_children} />}
            </>
          ) : (
            <>
              <button type="button" data-crumb="all" data-title={crumbs.length === 0 ? "" : undefined} className={cn("min-w-0 truncate hover:underline", crumbs.length === 0 && "font-semibold")} onClick={() => setFocus(null)}>
                {frame.project}
              </button>
              {frame.project_children != null && <ChildCount of={frame.project_children} />}
            </>
          )}
          {frame !== null &&
            frame.focus !== null &&
            crumbs.map((c, i) => (
              <span key={c.id} className="flex min-w-0 items-center gap-1">
                <span className="text-muted-foreground">›</span>
                <button type="button" data-crumb={c.id} data-title={i === crumbs.length - 1 ? "" : undefined} title={c.text} className={cn("min-w-0 truncate hover:underline", i === crumbs.length - 1 && "font-semibold")} onClick={() => setFocus(c.id)}>
                  {c.text}
                </button>
                {c.children != null && <ChildCount of={c.children} />}
              </span>
            ))}
        </nav>
        <span className="min-w-0 flex-1" />
        {/* `code ▾`: which code the views follow (screens/02 §5, §8). What it filters by is said, and one click clears it: `On blog/feed.py::rank_posts ✕` */}
        {kept.code !== "all" && (
          <span data-part="on-code" className="flex min-w-0 items-center gap-0.5 truncate font-[family-name:var(--editor-font)] text-[11px]">
            {(kept.code === "node" ? haveNode : haveFocus) ? (list?.on?.words ?? "") : kept.code === "node" ? "no node selected" : "no focus on the canvas"}
            <BarButton icon="close" label="Show the tasks on all the code" data-part="clear-code" className="size-[18px] flex-none" onClick={() => setCode("all")} />
          </span>
        )}
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button type="button" variant="ghost" size="xs" data-part="code-menu" className="flex-none" />}>code: {kept.code === "all" ? "All" : kept.code === "focus" ? "Under the focus" : "On the node"} ▾</DropdownMenuTrigger>
          <DropdownMenuContent>
            <DropdownMenuItem data-code="all" onClick={() => setCode("all")}>
              All
            </DropdownMenuItem>
            <DropdownMenuItem data-code="focus" onClick={() => setCode("focus")}>
              Under the canvas's focus
            </DropdownMenuItem>
            <DropdownMenuItem data-code="node" onClick={() => setCode("node")}>
              On the selected node
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
        <input
          ref={searchBox}
          type="search"
          data-part="search"
          aria-label="Search tasks"
          placeholder="Search tasks… ( / )"
          value={search}
          className="h-[22px] w-[200px] min-w-[80px] rounded-[5px] border border-border bg-input px-2 text-[12px] outline-none focus:border-[color:var(--ring)]"
          onChange={(e) => setSearch(e.target.value)}
        />
        <Button type="button" variant={turnOpen ? "secondary" : "ghost"} size="xs" data-part="turn-button" aria-expanded={turnOpen} className="flex-none" onClick={() => setTurnOpen(!turnOpen)}>
          Your turn{yours > 0 ? ` ${yours}` : ""}
        </Button>
        <BarButton icon="question" label="What the marks mean" data-part="legend-button" aria-pressed={legendOpen} onClick={() => setLegend(!legendOpen)} />
        <BarButton icon="add" label="Add a task" data-part="add" onClick={() => void request("taskAdd", { id: selected ?? frame?.top ?? "" }).catch(() => {})} disabled={frame === null || !frame.store || (selected === null && frame.top === null)} />
      </div>
      {/* the two lists that drop over the view from the head: over the page, not inside its bar */}
      {turnOpen && <YourTurn turn={turn} selected={selected} onClose={() => setTurnOpen(false)} />}
      {legendOpen && frame !== null && (
        <div className="absolute top-[58px] right-2 z-30 w-[380px] [&>div]:static [&>div]:max-h-[60vh]">
          <Legend legend={frame.legend} />
        </div>
      )}
      <div className={cn("flex min-h-0 min-w-0 flex-1", narrow ? "flex-col" : "flex-row")}>
        <div className="flex min-h-0 min-w-0 flex-1 flex-col" data-part="view">
          {frame === null ? null : !frame.store ? (
            <p data-part="message" className="px-4 py-3 text-[13px] text-muted-foreground">
              {frame.message}
            </p>
          ) : frame.message !== null && (view !== "list" || list?.total === 0) ? (
            <Empty frame={frame} />
          ) : (
            <>
              {frame.problems_line !== null && (
                <div className="flex-none px-3 py-1 text-[11px] text-[color:var(--vscode-editorWarning-foreground,#cca700)]" data-part="problems-line">
                  <button type="button" aria-expanded={problemsOpen} className="hover:underline" onClick={() => setProblemsOpen(!problemsOpen)}>
                    {frame.problems_line}
                  </button>
                  {problemsOpen && (
                    <ul data-part="problems" className="mt-0.5 text-muted-foreground">
                      {frame.problems.map((p) => (
                        <li key={p}>{p}</li>
                      ))}
                    </ul>
                  )}
                </div>
              )}
              {view === "overview" ? (
                overview !== null && (
                  <OverviewView
                    view={overview}
                    selected={selected}
                    actions={{
                      select,
                      focus: zoom,
                      press: (id, button) => (button.verb === "look" ? select(id) : doButton(id, button)),
                      drafts: showDrafts,
                    }}
                  />
                )
              ) : view === "board" ? (
                board !== null && <BoardView view={board} selected={selected} hovered={hovered} actions={{ select, focus: zoom, press: (id, button) => doButton(id, button), show: setBoardShow, hover: setHovered }} />
              ) : view === "order" ? (
                order !== null && <OrderView view={order} selected={selected} picked={picked} chained={chained} actions={{ select, leaf: (id) => (select(id), chainLeaf(id)), clear: () => chainLeaf(null), focus: zoom, pick: pickArrow, drawn: () => setBoxMoved((n) => n + 1), fold: toggleLane, all: setAllLanes }} />
              ) : view === "backlog" ? (
                backlog !== null && (
                  <BacklogView
                    view={backlog}
                    selected={selected}
                    copied={copied}
                    actions={{ select, move: (id, place, target) => moveTask(id, place, target), planIt: (id, line) => planIt(id, backlog, line), addIdea: (under) => void request("taskAddIdea", { id: under }).catch(() => {}) }}
                  />
                )
              ) : (
                list !== null && (
                  <>
                    <ListView list={list} items={items} selected={selected} cursor={cursor} onSelect={select} onZoom={zoom} scroller={scroller} width={null} />
                    {rows.length === 0 && (
                      <p data-part="none" className="px-4 py-3 text-[13px] text-muted-foreground">
                        {searching ? `No task matches “${search.trim()}”.` : (list.on?.none ?? "Nothing under this task.")}
                      </p>
                    )}
                  </>
                )
              )}
            </>
          )}
        </div>
        {panelShown && !narrow && <PanelResize width={panelPx} page={width} onLive={setLive} onKeep={setPanelWidth} />}
        {panelShown && <TaskPanel side={narrow ? "under" : "right"} width={panelPx} />}
      </div>
    </div>
  );
}

/** *No plan yet* (screens/02 §9): what a plan is in two lines, and the line to hand an agent, with a button that copies it. */
function Empty({ frame }: { frame: TasksFrame }) {
  const [copied, setCopied] = useState(false);
  const hint = frame.plan_hint;
  return (
    <div data-part="no-plan" className="flex flex-col gap-2 px-4 py-4 text-[13px]">
      <p data-part="message" className="text-muted-foreground">
        {frame.message}
      </p>
      {hint && (
        <>
          {hint.lines.map((l) => (
            <p key={l} data-part="hint-line">
              {l}
            </p>
          ))}
          <div className="flex items-center gap-2">
            <code data-part="hint-copy" className="rounded bg-[color:var(--card-badge-bg)] px-2 py-1 font-[family-name:var(--editor-font)] text-[12px]">
              {hint.copy}
            </code>
            <BarButton
              icon={copied ? "check" : "copy"}
              label={copied ? "Copied" : "Copy the line"}
              data-part="hint-copy-button"
              onClick={() =>
                void request("copyText", { text: hint.copy }).then(
                  () => (setCopied(true), setTimeout(() => setCopied(false), 2000)),
                  () => {},
                )
              }
            />
          </div>
        </>
      )}
    </div>
  );
}

