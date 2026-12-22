import type { TaskPanelCounts, TaskSections, TaskTouchRow } from "@vnoc/shared/tasks.ts";
import { setPlannedShown, usePlannedShown } from "../../state/plannedShown.ts";
import { Mono } from "../look/Mono.tsx";
import { NodeName } from "../look/NodeName.tsx";
import { RoleMark } from "../look/RoleMark.tsx";
import { InPlace } from "./InPlace.tsx";
import { Line, Section } from "./Section.tsx";

/** The longest file path drawn whole in a touch's row. */
const FILE = 30;

interface Editing {
  editing: string | null;
  onEdit: (node: string) => void;
  onKeep: (touch: TaskTouchRow, text: string) => void;
  onCancel: () => void;
}

/**
 * **One node the task touches**: role mark (in WRITE, the role as a word too), the node's name (its kind's icon, the full address in the tooltip), its file, and where the node is (*here*, *planned 1.1.1 · waits for it*)
 * as a chip at the right; the touch's why on a line of its own under it. The pencil on a why is drawn where the core says its edit is allowed (`edit`): it is the TK24a edit, where it was.
 */
function Touch({ touch, word, editing, onEdit, onKeep, onCancel }: { touch: TaskTouchRow; word: boolean } & Editing) {
  const off = usePlannedShown((s) => s.shown) === false;
  return (
    <div data-part="touch" data-role={touch.role}>
      <Line className="flex-wrap">
        <RoleMark mark={touch.mark} role={touch.word} />
        {word && <span data-part="role-word" className="flex-none text-muted-foreground">{touch.word}</span>}
        <NodeName node={touch.node} className="flex-none" />
        {touch.file !== null && <Mono cut={FILE} className="min-w-0 flex-none text-[11px] text-muted-foreground">{touch.file}</Mono>}
        <span className="min-w-0 flex-1" />
        <span data-part="place" data-place={touch.place.kind} className="max-w-full flex-none rounded-full border border-[color:var(--panel-line)] px-1.5 text-[11px] text-muted-foreground">
          {touch.place.text}
        </span>
      </Line>
      {/* a write into a new file or folder that no task creates: the core says so, the outermost first */}
      {touch.implied.map((one) => (
        <div key={one.path} data-part="touch-implied" className="min-w-0 break-words pb-1 pl-8 text-[12px] leading-[17px] text-muted-foreground">
          <Mono>{one.path}</Mono> {one.says}
        </div>
      ))}
      {/* a node that is planned is on the code only while Show Planned Nodes is on */}
      {off && touch.place.kind === "planned" && (
        <div data-part="not-shown" data-node={touch.node.address} className="flex min-w-0 flex-wrap items-baseline gap-1.5 pb-1 pl-8 text-[12px] leading-[17px] text-muted-foreground">
          <span>planned: not shown (Show Planned Nodes is off)</span>
          <button type="button" data-part="show-planned" className="flex-none underline underline-offset-2 hover:text-foreground" onClick={() => setPlannedShown(true)}>
            Show
          </button>
        </div>
      )}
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
  );
}

/**
 * **What the task touches** (docs/29-tasks/screens/02 §6, build/06 LOOK1): two blocks as the brief has, **WRITE** (the node it writes, its role in words) and **READS** (each with its why); a draft's **ABOUT** nodes
 * are a third. A block with no row is not drawn.
 */
export function Touches({ sections, counts, ...editing }: { sections: TaskSections; counts: TaskPanelCounts } & Editing) {
  const blocks = [
    { name: "Write", part: "write", rows: sections.write, count: counts.write },
    { name: "Reads", part: "reads", rows: sections.reads, count: counts.reads },
    { name: "About", part: "about", rows: sections.about, count: counts.about },
  ];
  return (
    <>
      {blocks.map(
        (block) =>
          block.rows.length > 0 && (
            <Section key={block.part} name={block.name} part={block.part} count={block.count}>
              {block.rows.map((touch) => (
                <Touch key={`${touch.role} ${touch.node.address}`} touch={touch} word={block.part === "write"} {...editing} />
              ))}
            </Section>
          ),
      )}
    </>
  );
}
