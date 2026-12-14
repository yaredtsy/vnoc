import { Codicon } from "@/components/Codicon.tsx";
import { KINDS, kindIcon } from "@/node-card/kinds.ts";
import { cn } from "@/lib/utils.ts";
import type { TaskNodeRef } from "@vnoc/shared/tasks.ts";
import type { Kind } from "@vnoc/shared/messages.ts";
import { cutMiddle } from "./cut.ts";

/** The longest name drawn whole: past it the name is cut in the middle and the tooltip has it all. */
const LONGEST = 34;

/** What a card of the canvas draws for each kind: a kind the page does not know (a newer V-NOC) is a file. */
const styleOf = (kind: string) => KINDS[kind as Kind] ?? KINDS.file;

/**
 * A node's name (docs/29-tasks/screens/02 §4): the kind's icon and colour that the canvas uses for it, then the name; the full address is the tooltip. **It is in the editor's font**, as every address,
 * command and id is, and nothing else is. A long name is cut in the middle (§9).
 */
export function NodeName({ node, className }: { node: TaskNodeRef; className?: string }) {
  const style = styleOf(node.kind);
  return (
    <span data-part="node" data-kind={node.kind} title={node.address} className={cn("inline-flex min-w-0 items-center gap-1", className)}>
      <Codicon name={kindIcon(node.kind in KINDS ? (node.kind as Kind) : "file", false)} className="flex-none text-[13px] @max-[240px]/row:hidden!" />
      <span data-mono className="min-w-0 truncate font-[family-name:var(--editor-font)]" style={{ color: style.color }}>
        {cutMiddle(node.name, LONGEST)}
      </span>
    </span>
  );
}
