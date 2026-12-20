import type { TaskPanelCounts, TaskSections, TaskTouchRow } from "@vnoc/shared/tasks.ts";
import { Mono } from "../look/Mono.tsx";
import { NodeName } from "../look/NodeName.tsx";
import { RoleMark } from "../look/RoleMark.tsx";
import { InPlace } from "./InPlace.tsx";
import { Line, Section } from "./Section.tsx";

/** The longest file path drawn whole in a touch's row. */
const FILE = 30;

/**
 * **Touches** (docs/29-tasks/screens/02 §6, layout A): a row for each: role mark, the node's name (its kind's icon, the full address in the tooltip), its file, and where the node is (*here*, *planned 1.1.1*) as a
 * chip at the right; the touch's why on a line of its own under it. The pencil on a why is drawn where the core says its edit is allowed
 * (`edit`): it is the TK24a edit, where it was.
 */
export function Touches({ sections, counts, editing, onEdit, onKeep, onCancel }: { sections: TaskSections; counts: TaskPanelCounts; editing: string | null; onEdit: (node: string) => void; onKeep: (touch: TaskTouchRow, text: string) => void; onCancel: () => void }) {
  if (sections.touches.length === 0) return null;
  return (
    <Section name="Touches" part="touches" count={counts.touches}>
      {sections.touches.map((touch) => (
        <div key={`${touch.role} ${touch.node.address}`} data-part="touch">
          <Line>
            <RoleMark mark={touch.mark} role={touch.role} />
            <NodeName node={touch.node} className="flex-none" />
            {touch.file !== null && <Mono cut={FILE} className="min-w-0 flex-none text-[11px] text-muted-foreground">{touch.file}</Mono>}
            <span className="min-w-0 flex-1" />
            <span data-part="place" data-place={touch.place.kind} className="flex-none rounded-full border border-[color:var(--panel-line)] px-1.5 text-[11px] text-muted-foreground">
              {touch.place.text}
            </span>
          </Line>
          {/* a write into a new file or folder that no task creates: the core says so, the outermost first */}
          {touch.implied.map((one) => (
            <div key={one.path} data-part="touch-implied" className="min-w-0 break-words pb-1 pl-8 text-[12px] leading-[17px] text-muted-foreground">
              <Mono>{one.path}</Mono> {one.says}
            </div>
          ))}
          {/* a write has no why: its words are the task's description; a read says its own */}
          {(touch.why !== null || touch.edit) && (
          <div className="flex min-w-0 items-baseline gap-1.5 pb-1 pl-8 text-[12px] leading-[17px] text-muted-foreground">
            {editing === `why:${touch.node.address}` ? (
              <InPlace initial={touch.why ?? ""} label={`Why of ${touch.node.address}`} onKeep={(text) => onKeep(touch, text)} onCancel={onCancel} />
            ) : (
              <>
                <span data-part="touch-why" title={touch.why ?? undefined} className="min-w-0 break-words">
                  {touch.why ?? ""}
                </span>
                {touch.edit && (
                  <button type="button" data-part="edit-why" title="Edit the why" className="flex-none hover:text-foreground" onClick={() => onEdit(touch.node.address)}>
                    ✎
                  </button>
                )}
              </>
            )}
          </div>
          )}
        </div>
      ))}
    </Section>
  );
}
