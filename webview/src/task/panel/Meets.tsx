import type { TaskMeetRow } from "@vnoc/shared/tasks.ts";
import { Mono } from "../look/Mono.tsx";
import { NodeName } from "../look/NodeName.tsx";
import { TaskRow } from "../look/TaskRow.tsx";
import { selectTask } from "../store.ts";
import { Section } from "./Section.tsx";

/**
 * **Meets** (docs/29-tasks/model/00 §5, screens/02 §6): the other tasks that work on a node this task works on, a row for each meeting, with the node and the core's words for it (*both change it*). A parent has the
 * meetings of the leaves under it with leaves outside it, and says which of its leaves meets. Information: nothing here waits for anything. A click selects the other task.
 */
export function Meets({ count, meets }: { count: number; meets: readonly TaskMeetRow[] }) {
  if (meets.length === 0) return null;
  return (
    <Section name="Meets" part="meets" count={count}>
      <div data-part="meets-rows">
        {meets.map((m) => (
          <div key={`${m.mine?.id ?? ""}~${m.row.id}~${m.node.address}~${m.name}`} data-part="meet" data-name={m.name}>
            {m.mine !== null && (
              <div data-part="meet-mine" className="pl-1 text-[12px] leading-[17px] text-muted-foreground">
                <button type="button" className="hover:text-foreground hover:underline" onClick={() => selectTask(m.mine?.id ?? "")}>
                  {m.mine.number !== null && <Mono>{m.mine.number}</Mono>} {m.mine.line}
                </button>
              </div>
            )}
            <TaskRow
              list
              flush
              face={{ ...m.row, chips: [] }}
              kind={m.row.kind}
              selected={false}
              focused={false}
              right={
                <span data-part="meet-words" title={m.name} className="inline-flex items-center gap-1">
                  <span>{m.words}</span>
                  {/* the row of a leaf is named by its own node, which is the one met on in most cases: the node is said only when it is another */}
                  {m.row.node?.address !== m.node.address && <NodeName node={m.node} />}
                </span>
              }
              onClick={() => selectTask(m.row.id)}
            />
          </div>
        ))}
      </div>
    </Section>
  );
}
