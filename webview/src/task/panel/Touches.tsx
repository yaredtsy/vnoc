import type { TaskSections, TaskTouchRow } from "@vnoc/shared/tasks.ts";
import { Mono } from "../look/Mono.tsx";
import { NodeName } from "../look/NodeName.tsx";
import { RoleMark } from "../look/RoleMark.tsx";
import { InPlace } from "./InPlace.tsx";
import { Line, Section } from "./Section.tsx";

/** The longest file path drawn whole in a touch's row. */
const FILE = 30;

/**
 * **Touches** (docs/29-tasks/screens/02 §6): one row each: role mark, the node's name (its kind's icon, the full address in the tooltip), its file, why, and where the node is (*here*, *planned 1.1.1*). A leaf's
 * ripple is its nodes indented under the write, each with its tie. The pencil on a why is drawn where the core says its edit is allowed (`edit`): it is the TK24a edit, where it was.
 */
export function Touches({ sections, editing, onEdit, onKeep, onCancel }: { sections: TaskSections; editing: string | null; onEdit: (node: string) => void; onKeep: (touch: TaskTouchRow, text: string) => void; onCancel: () => void }) {
  if (sections.touches.length === 0) return null;
  return (
    <Section name="Touches" part="touches">
      {sections.touches.map((touch) => (
        <Line key={`${touch.depth} ${touch.role} ${touch.node.address}`} part="touch" indent={touch.depth}>
          <RoleMark mark={touch.mark} role={touch.role} />
          <NodeName node={touch.node} className="flex-none" />
          {touch.file !== null && <Mono cut={FILE} className="flex-none text-[11px] text-muted-foreground">{touch.file}</Mono>}
          {touch.tie !== null && <span className="flex-none text-[11px] text-muted-foreground">{touch.tie}</span>}
          {editing === `why:${touch.node.address}` ? (
            <InPlace initial={touch.why ?? ""} label={`Why of ${touch.node.address}`} onKeep={(text) => onKeep(touch, text)} onCancel={onCancel} />
          ) : (
            <>
              <span data-part="touch-why" title={touch.skipped ?? touch.why ?? undefined} className="min-w-0 flex-1 truncate text-muted-foreground">
                {touch.skipped !== null ? `skipped: ${touch.skipped}` : (touch.why ?? "")}
              </span>
              {touch.edit && (
                <button type="button" data-part="edit-why" title="Edit the why" className="flex-none text-muted-foreground hover:text-foreground" onClick={() => onEdit(touch.node.address)}>
                  ✎
                </button>
              )}
              <span data-part="place" data-place={touch.place.kind} className="flex-none text-[11px] text-muted-foreground">
                {touch.place.text}
              </span>
            </>
          )}
        </Line>
      ))}
    </Section>
  );
}
