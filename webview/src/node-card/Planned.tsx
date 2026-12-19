// What the plan puts on a card (docs/29-tasks/screens/02 §7, build/05 TK25): the second line and the foot of a ghost's card, the dim `↗` of a node that is not written, and the lines `▣ n` opens to. Draws; every word is the core's.

import { Codicon } from "@/components/Codicon.tsx";
import { IconButton } from "@/components/IconButton.tsx";
import { SITE_LIST_PAD, SITE_ROW_H, FOOTER_H, LINE_H, META_H, type Placed } from "../canvas/layout.ts";
import { request } from "../host.ts";
import { useMarks } from "../state/onCode.ts";
import { markLine } from "../state/planned.ts";
import type { TaskGhost } from "@vnoc/shared/tasks.ts";
import { NAME_X } from "./rows.ts";

/** A ghost's second line: its state, the leaf that makes it, who has it (`planned · 1.1.2 · claude-A`). */
export function GhostMeta({ ghost }: { ghost: TaskGhost }) {
  return (
    <div className="flex flex-none items-center pr-3 text-[11px] text-muted-foreground" style={{ height: META_H, paddingLeft: NAME_X }} data-part="ghost-state">
      <span className="min-w-0 flex-1 truncate" title={ghost.words}>
        {ghost.words}
      </span>
    </div>
  );
}

/** What it is for, under the state: the description of the leaf that makes it (its own, or the one above it), in the footer's place. */
export function GhostFooter({ ghost }: { ghost: TaskGhost }) {
  return (
    <>
      <div className="flex-none" style={{ height: LINE_H, background: "color-mix(in srgb, var(--card-border) 60%, transparent)" }} />
      <div className="flex min-h-[21px] flex-[0_1_auto] items-center pr-2 text-[11px] italic text-muted-foreground" style={{ height: FOOTER_H, paddingLeft: NAME_X }} data-part="ghost-description">
        <span className="min-w-0 flex-1 truncate" title={ghost.description ?? undefined}>
          {ghost.description ?? (ghost.implied ? "nothing creates it yet: the first leaf that writes into it will" : "")}
        </span>
      </div>
    </>
  );
}

/** A ghost has no code: `↗` is there and dim, and says so. */
export function GhostStrip() {
  return (
    <div className="flex flex-none items-center text-muted-foreground">
      <IconButton className="nodrag nopan size-[22px] opacity-40" label="Go to Code: not written yet" disabled variant="ghost">
        <Codicon name="link-external" />
      </IconButton>
    </div>
  );
}

/** `▣ n` opened: one line for each open task, the ones that write the node first. A click on a line selects its task. */
export function MarkList({ node }: { node: Placed }) {
  const marks = useMarks(node.id);
  if (!marks || node.taskRows === 0) return null;
  return (
    <ul className="nodrag nopan nowheel m-0 flex-none list-none overflow-hidden border-t border-[color:var(--card-border)] p-0 text-[11px]" style={{ paddingLeft: NAME_X, paddingTop: SITE_LIST_PAD / 2, paddingBottom: SITE_LIST_PAD / 2 }} data-part="marks-open">
      {marks.tasks.map((row, i) => (
        <li key={`${row.task}-${i}`} style={{ height: SITE_ROW_H }} className="flex items-center whitespace-nowrap">
          <button type="button" className="min-w-0 cursor-pointer truncate text-left text-muted-foreground hover:text-foreground" title={markLine(row)} onClick={() => void request("taskSelect", { id: row.task }).catch(() => {})}>
            {markLine(row)}
          </button>
        </li>
      ))}
    </ul>
  );
}
