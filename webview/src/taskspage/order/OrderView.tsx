import { useLayoutEffect, useRef, useState } from "react";

import { cn } from "@/lib/utils.ts";
import type { TaskOrderArrow, TaskOrderLane, TaskOrderLeaf, TasksOrder } from "@vnoc/shared/tasks.ts";
import { TaskRow } from "../../task/look/TaskRow.tsx";
import { TONE_COLOR, dueLook } from "../due.ts";
import { LAYER, chainOf, key } from "./chain.ts";

/** What the Order does with a click: the page's own selection and focus, and the arrow it reads. */
export interface OrderActions {
  select(id: string): void;
  /** a click on a leaf: it is selected, and its chain is brought to the front; the same leaf again puts all back */
  leaf(id: string): void;
  /** a click on empty space: the chain goes back */
  clear(): void;
  /** `⌖` or a double-click on a lane: the page goes in */
  focus(id: string): void;
  /** a click on an arrow: both its ends are ringed and its reason said */
  pick(arrow: { from: string; to: string } | null): void;
  /** the arrows were measured and drawn: the page tells the suite what it drew once more */
  drawn(): void;
}

interface Drawn {
  arrow: TaskOrderArrow;
  d: string;
}

/** The columns of every lane: the lane's own head first, then one for each column of the Order. */
const template = (columns: number) => `minmax(170px,210px) repeat(${columns}, minmax(210px, 1fr))`;

/**
 * **The Order** (docs/29-tasks/screens/02 §5.4): what comes after what. A lane for each task under the focus, its leaves in the columns the core put them in (*now*, *then*, *after that* …); an arrow for each need, from the
 * leaf that is waited for to the one that waits, short inside a lane and long between two. The longest chain is drawn stronger, a need by hand dashed, one that is met dim. **The cards are above the arrows.** A click on a leaf
 * selects it and brings its chain (the core's: everything it waits for and everything that waits for it) to the front, the rest dim; a click on an arrow rings both its ends, says why, and brings the chain it is part of to the
 * front; a click on empty space, or on the same leaf again, puts all back. **Nothing here is ordered, counted or worded**: the columns, the arrows, the reasons and the counts are the core's; the page draws them, and measures where the cards stand to join them.
 */
export function OrderView({ view, selected, picked, chained, actions }: { view: TasksOrder; selected: string | null; picked: { from: string; to: string } | null; chained: string | null; actions: OrderActions }) {
  const content = useRef<HTMLDivElement>(null);
  const [lines, setLines] = useState<Drawn[]>([]);
  const [size, setSize] = useState({ width: 0, height: 0 });
  const columns = view.columns.length;

  // the arrows join the cards where they stand: measured after the layout, and again when the page is resized
  useLayoutEffect(() => {
    const root = content.current;
    if (!root) return;
    const draw = () => {
      const origin = root.getBoundingClientRect();
      const at = (id: string) => root.querySelector(`[data-leaf="${CSS.escape(id)}"]`)?.getBoundingClientRect() ?? null;
      const out: Drawn[] = [];
      for (const arrow of view.arrows) {
        const f = at(arrow.from);
        const t = at(arrow.to);
        if (f === null || t === null) continue;
        const [x1, y1, x2, y2] = [f.right - origin.left, f.top + 11 - origin.top, t.left - origin.left, t.top + 11 - origin.top];
        let d: string;
        if (x2 - x1 >= 12) {
          const dx = Math.max(24, (x2 - x1) / 2);
          d = `M ${x1} ${y1} C ${x1 + dx} ${y1}, ${x2 - dx} ${y2}, ${x2} ${y2}`;
        } else {
          // the two stand in one column (a need that is met, or a leaf already in hand): from the foot of the one to the head of the other
          const down = t.top >= f.top;
          const [sx, sy] = [(f.left + f.right) / 2 - origin.left, (down ? f.bottom : f.top) - origin.top];
          const [ex, ey] = [(t.left + t.right) / 2 - origin.left, (down ? t.top : t.bottom) - origin.top];
          const dy = Math.max(12, Math.abs(ey - sy) / 2) * (down ? 1 : -1);
          d = `M ${sx} ${sy} C ${sx} ${sy + dy}, ${ex} ${ey - dy}, ${ex} ${ey}`;
        }
        out.push({ arrow, d });
      }
      setLines(out);
      setSize({ width: root.scrollWidth, height: root.scrollHeight });
      requestAnimationFrame(() => actions.drawn());
    };
    draw();
    const watch = new ResizeObserver(draw);
    watch.observe(root);
    return () => watch.disconnect();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [view, selected]);

  const sel = chainOf(view, picked, chained);
  const inChain = new Set(sel?.leaves ?? []);
  const inChainArrows = new Set((sel?.arrows ?? []).map(key));
  const ringed = new Set(picked === null ? [] : [picked.from, picked.to]);
  const said = picked === null ? null : (view.arrows.find((a) => key(a) === key(picked))?.sentence ?? null);
  return (
    <div data-part="order" className="flex min-h-0 min-w-0 flex-1 flex-col">
      <div data-part="order-head" className="flex flex-none flex-wrap items-baseline gap-x-4 gap-y-0.5 border-b border-b-border px-3 py-1 text-[12px]">
        <span data-part="order-chain" className="font-semibold">
          {view.head.chain_words}
        </span>
        <span data-part="order-size" className="text-muted-foreground">
          {view.head.size}
        </span>
        <span className="flex items-center gap-3 text-[11px] text-muted-foreground" aria-hidden>
          <span className="flex items-center gap-1">
            <i className="inline-block h-0 w-5 border-t-[3px] border-t-[color:var(--ring)]" /> the longest chain
          </span>
          <span className="flex items-center gap-1">
            <i className="inline-block h-0 w-5 border-t-[1.5px] border-dashed border-t-muted-foreground" /> by hand
          </span>
        </span>
        <span data-part="order-picked" className="min-w-0 flex-1 truncate font-[family-name:var(--editor-font)] text-[11px]">
          {said ?? ""}
        </span>
      </div>
      {view.empty !== null ? (
        <p data-empty className="px-4 py-3 text-[13px] text-muted-foreground">
          {view.empty}
        </p>
      ) : (
        <div data-part="order-scroll" className="min-h-0 flex-1 overflow-auto p-3" onClick={(e) => !(e.target as Element).closest("[data-leaf], [data-part=lane-head], [data-arrow]") && actions.clear()}>
          <div ref={content} data-part="order-content" className="relative w-max min-w-full">
            <div className="grid text-[11px] tracking-wide text-muted-foreground uppercase" style={{ gridTemplateColumns: template(columns) }}>
              <span />
              {view.columns.map((c) => (
                <span key={c.index} data-column-head={c.index} className="border-l border-l-border px-2 pb-1">
                  {c.title}
                </span>
              ))}
            </div>
            {view.lanes.map((lane) => (
              <Lane key={lane.id} lane={lane} columns={columns} selected={selected} ringed={ringed} chain={sel === null ? null : inChain} actions={actions} />
            ))}
            {/* the arrows are under the cards (a card is opaque); a chain that is picked has its arrows in a layer of their own, over the dim cards and under its own */}
            <svg data-part="order-arrows" data-layer="under" className="pointer-events-none absolute top-0 left-0" style={{ zIndex: LAYER.arrows }} width={size.width} height={size.height} aria-hidden>
              <defs>
                <marker id="order-head" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto">
                  <path d="M0,0 L8,4 L0,8 z" fill="var(--vscode-editorLineNumber-foreground, #858585)" />
                </marker>
                <marker id="order-head-strong" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto">
                  <path d="M0,0 L8,4 L0,8 z" fill="var(--ring)" />
                </marker>
              </defs>
              {lines.filter(({ arrow }) => !inChainArrows.has(key(arrow))).map(({ arrow, d }) => (
                <ArrowLine key={key(arrow)} arrow={arrow} d={d} layer="under" strong={sel === null && (arrow.chain || (picked !== null && key(picked) === key(arrow)))} dim={sel !== null} onPick={actions.pick} />
              ))}
            </svg>
            {sel !== null && (
              <svg data-part="order-arrows" data-layer="over" className="pointer-events-none absolute top-0 left-0" style={{ zIndex: LAYER.pickedArrows }} width={size.width} height={size.height} aria-hidden>
                {lines.filter(({ arrow }) => inChainArrows.has(key(arrow))).map(({ arrow, d }) => (
                  <ArrowLine key={key(arrow)} arrow={arrow} d={d} layer="over" strong dim={false} onPick={actions.pick} />
                ))}
              </svg>
            )}
          </div>
        </div>
      )}
    </div>
  );
}

/** One arrow: the path, and a wider one that takes the click. Strong when it is on the picked chain (or, with nothing picked, on the longest one); dim when something is picked and it is not on its chain. */
function ArrowLine({ arrow, d, layer, strong, dim, onPick }: { arrow: TaskOrderArrow; d: string; layer: "under" | "over"; strong: boolean; dim: boolean; onPick: (a: { from: string; to: string }) => void }) {
  return (
    <g
      data-arrow={key(arrow)}
      data-from={arrow.from}
      data-to={arrow.to}
      data-chain={arrow.chain}
      data-by-hand={arrow.by_hand}
      data-between={arrow.between}
      data-met={arrow.met}
      data-dashed={arrow.by_hand}
      data-strong={strong}
      data-picked={layer === "over"}
      data-dim={dim}
      data-layer={layer}
    >
      <title>{arrow.sentence}</title>
      <path
        d={d}
        fill="none"
        stroke={strong ? "var(--ring)" : "var(--vscode-editorLineNumber-foreground, #858585)"}
        strokeWidth={strong ? 2.5 : 1.25}
        strokeDasharray={arrow.by_hand ? "5 4" : undefined}
        opacity={dim ? 0.2 : arrow.met && !strong ? 0.4 : 1}
        markerEnd={strong ? "url(#order-head-strong)" : "url(#order-head)"}
      />
      <path d={d} fill="none" stroke="transparent" strokeWidth={12} style={{ pointerEvents: "stroke", cursor: "pointer" }} onClick={() => onPick(arrow)} />
    </g>
  );
}

function Lane({ lane, columns, selected, ringed, chain, actions }: { lane: TaskOrderLane; columns: number; selected: string | null; ringed: ReadonlySet<string>; chain: ReadonlySet<string> | null; actions: OrderActions }) {
  const look = lane.due === null ? null : dueLook(lane.due);
  const cell = (index: number) => lane.leaves.filter((l) => l.column === index);
  return (
    <div data-lane={lane.id} data-number={lane.number ?? undefined} className="grid border-t border-t-border py-1.5" style={{ gridTemplateColumns: template(columns) }} onDoubleClick={() => lane.has_children && actions.focus(lane.id)}>
      <div data-part="lane-head" className="flex min-w-0 flex-col gap-0.5 pr-2">
        <TaskRow list strong face={lane} kind={lane.kind} selected={lane.id === selected} focused={false} onClick={() => (actions.select(lane.id), actions.clear())} />
        {look !== null && (
          <span data-part="lane-due" title={look.title} className="pl-[34px] text-[11px]" style={{ color: TONE_COLOR[look.tone] }}>
            due {look.text}
          </span>
        )}
        {lane.commits.map((c) => (
          <span key={c.task} data-part="lane-commit" title={c.message} className="truncate pl-[34px] text-[11px] text-muted-foreground">
            ● {c.text}
          </span>
        ))}
      </div>
      {Array.from({ length: columns }, (_, index) => (
        <div key={index} data-cell={index} className="flex min-w-0 flex-col gap-1.5 border-l border-l-border px-2">
          {cell(index).map((leaf) => (
            <Leaf key={leaf.id} leaf={leaf} selected={leaf.id === selected} ringed={ringed.has(leaf.id)} picked={chain !== null && chain.has(leaf.id)} dim={chain !== null && !chain.has(leaf.id)} onSelect={() => actions.leaf(leaf.id)} />
          ))}
        </div>
      ))}
    </div>
  );
}

function Leaf({ leaf, selected, ringed, picked, dim, onSelect }: { leaf: TaskOrderLeaf; selected: boolean; ringed: boolean; picked: boolean; dim: boolean; onSelect: () => void }) {
  return (
    <div
      data-leaf={leaf.id}
      data-task={leaf.id}
      data-column={leaf.column}
      data-chain={leaf.chain}
      data-ringed={ringed}
      data-picked={picked}
      data-dim={dim}
      // the card is opaque, whatever the theme's card colour is: the arrows go under it. A dim card dims what is in it, not its paint
      style={{ position: "relative", zIndex: picked ? LAYER.pickedCards : LAYER.cards, background: "linear-gradient(var(--card), var(--card)), var(--background)" }}
      className={cn("min-w-0 rounded-md border", ringed ? "border-[color:var(--ring)] shadow-[0_0_0_1px_var(--ring)]" : picked ? "border-[color:var(--ring)]" : leaf.chain && !dim ? "border-[color:var(--ring)]/50" : "border-border")}
    >
      <div className={cn(dim && "opacity-40")}>
        <TaskRow list face={leaf} kind="leaf" selected={selected} focused={false} onClick={onSelect} />
        {(leaf.waited_words !== null || leaf.outside.length > 0) && (
          <span className="flex flex-col px-2 pb-1 pl-[34px] text-[11px] text-muted-foreground">
            {leaf.waited_words !== null && <span data-part="waited">{leaf.waited_words}</span>}
            {leaf.outside.map((o) => (
              <span key={o.id} data-part="outside" title={o.reason} className="truncate">
                ↥ waits for {o.line}
              </span>
            ))}
          </span>
        )}
      </div>
    </div>
  );
}
