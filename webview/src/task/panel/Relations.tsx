import type { TaskRelation } from "@vnoc/shared/tasks.ts";
import { NodeName } from "../look/NodeName.tsx";
import { TaskRow } from "../look/TaskRow.tsx";
import { selectTask } from "../store.ts";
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

/** **Waits for** and **waited for by** (docs/29-tasks/screens/02 §6): task rows, each saying its reason in a few words on the right. A click selects that task. */
export function Relations({ name, part, count, rows }: { name: string; part: string; count: number; rows: readonly TaskRelation[] }) {
  if (rows.length === 0) return null;
  return (
    <Section name={name} part={part} count={count}>
      {rows.map((r) => (
        <TaskRow key={r.row.id} list flush face={r.row} kind={r.row.kind} selected={false} focused={false} right={<Reason relation={r} />} onClick={() => selectTask(r.row.id)} />
      ))}
    </Section>
  );
}
