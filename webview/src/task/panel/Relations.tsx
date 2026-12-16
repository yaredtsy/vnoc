import { Fragment } from "react";

import type { TaskRelation, TaskWaitItem, TaskWaits } from "@vnoc/shared/tasks.ts";
import { cn } from "@/lib/utils.ts";
import { NodeName } from "../look/NodeName.tsx";
import { TaskRow } from "../look/TaskRow.tsx";
import { selectTask, setWaitsMode, toggleWait, useTaskPanel } from "../store.ts";
import { Section } from "./Section.tsx";

/** Why, in a few words: *reads* `save_like`, and *+1* when there is more than one reason between the two tasks. All of it is the core's; the node's name is drawn as a node's. */
function Reason({ relation }: { relation: TaskRelation }) {
  const { words, node, more } = relation.reason;
  return (
    <span data-part="reason" className="inline-flex items-center gap-1">
      <span>{words}</span>
      {node !== null && <NodeName node={node} />}
      {more > 0 && <span>+{more}</span>}
    </span>
  );
}

/** *tree · flat* at the head of the block: the page's switch between what the core grouped and what it listed, for both blocks. */
function Mode({ mode }: { mode: "tree" | "flat" }) {
  return (
    <span data-part="waits-mode" data-mode={mode} className="inline-flex items-baseline gap-1">
      {(["tree", "flat"] as const).map((m, i) => (
        <Fragment key={m}>
          {i > 0 && <span aria-hidden>·</span>}
          <button type="button" data-part={`waits-mode:${m}`} aria-pressed={mode === m} className={cn("cursor-pointer hover:text-foreground", mode === m ? "font-semibold text-foreground" : "text-muted-foreground")} onClick={() => setWaitsMode(m)}>
            {m}
          </button>
        </Fragment>
      ))}
    </span>
  );
}

/** The items of one level: a task is a row with its reason; a group is a row with a chevron and the core's count words, and its items one level down while it is open. Nothing under a folded group is drawn. */
function Items({ part, items, depth }: { part: string; items: readonly TaskWaitItem[]; depth: number }) {
  const open = useTaskPanel((s) => s.waitsOpen);
  return items.map((item) => {
    if (item.kind === "row") {
      return (
        <div key={item.row.id} data-part="wait-item" data-kind="row" data-depth={depth}>
          <TaskRow list flush gutter face={item.row} kind={item.row.kind} inTree={{ depth, hasChildren: false, open: false, onToggle: () => {} }} selected={false} focused={false} right={<Reason relation={item} />} onClick={() => selectTask(item.row.id)} />
        </div>
      );
    }
    const key = `${part}:${item.row.id}`;
    const isOpen = open.includes(key);
    return (
      <Fragment key={item.row.id}>
        <div data-part="wait-item" data-kind="group" data-depth={depth} data-open={isOpen}>
          <TaskRow
            list
            flush
            gutter
            face={item.row}
            kind={item.row.kind}
            inTree={{ depth, hasChildren: true, open: isOpen, onToggle: () => toggleWait(key) }}
            selected={false}
            focused={false}
            right={<span data-part="group-words">{item.words}</span>}
            onClick={() => selectTask(item.row.id)}
          />
        </div>
        {isOpen && <Items part={part} items={item.items} depth={depth + 1} />}
      </Fragment>
    );
  });
}

/** **Waits for** and **waited for by** (docs/29-tasks/screens/02 §6): task rows, each saying its reason in a few words, grouped by where the tasks are (the core's groups, folded at first) or in a line (*flat*). A click selects that task. */
export function Relations({ name, part, count, waits }: { name: string; part: string; count: number; waits: TaskWaits }) {
  const mode = useTaskPanel((s) => s.waitsMode);
  if (waits.flat.length === 0) return null;
  return (
    <Section name={name} part={part} count={count} action={<Mode mode={mode} />}>
      <div data-part="waits" data-mode={mode}>
        {mode === "flat" ? (
          waits.flat.map((r) => <TaskRow key={r.row.id} list flush face={r.row} kind={r.row.kind} selected={false} focused={false} right={<Reason relation={r} />} onClick={() => selectTask(r.row.id)} />)
        ) : (
          <Items part={part} items={waits.tree} depth={0} />
        )}
      </div>
    </Section>
  );
}
