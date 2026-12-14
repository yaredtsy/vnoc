import { Codicon } from "@/components/Codicon.tsx";
import { Button } from "@/components/ui/button.tsx";
import { cn } from "@/lib/utils.ts";
import { HEADER_H, type Placed, canOpen } from "../canvas/layout.ts";
import { draftFor, isChanged } from "../state/draftRules.ts";
import { useGhost, useMarks } from "../state/onCode.ts";
import { useDrafts } from "../state/drafts.ts";
import { ActionStrip } from "./ActionStrip.tsx";
import { chevronAction } from "./chevronAction.ts";
import { editStateOf } from "./editState.ts";
import { KINDS, kindIcon } from "./kinds.ts";
import { CHEVRON, HEADER_PAD, KIND_ICON } from "./rows.ts";
import { GhostStrip } from "./Planned.tsx";
import { useNodeActions } from "./useNodeActions.ts";

/** Chevron (or ⌖ on the root of a focused view), kind icon, name, buttons. The opened folder, always open, has no chevron. */
export function NodeHeader({ node, contextId, focusRoot, selected }: { node: Placed; contextId: string; focusRoot: boolean; selected: boolean }) {
  const actions = useNodeActions(node.id, contextId, node.key);
  const action = chevronAction(node);
  const { title, color } = KINDS[node.kind];
  const icon = kindIcon(node.kind, node.inClass); // a call card shows its callee's kind, never the call icon
  // the card's edit state decides the code's slot of the buttons (`cardButtons`), and a dot before the name says the draft differs from its start
  const draft = useDrafts((s) => draftFor(s.drafts, node));
  const changed = draft !== undefined && isChanged(draft);
  const edit = { state: editStateOf(node.codeOpen, draft), changed };
  // a node a plan will make has no code to go to; one a leaf removes has its name struck through
  const ghost = useGhost(node.id);
  const removed = useMarks(node.id)?.removed === true;
  return (
    <div className="node-header flex flex-none items-center gap-1 pr-1" style={{ height: HEADER_H, paddingLeft: HEADER_PAD }}>
      {focusRoot ? (
        <span className="flex flex-none items-center justify-center text-[color:var(--card-selected)]" style={{ width: CHEVRON, height: CHEVRON }} title="the canvas is focused on this node">
          <Codicon name="target" />
        </span>
      ) : node.depth > 0 && canOpen(node) ? (
        <Button
          variant="ghost"
          size="icon-xs"
          className="nodrag nopan" style={{ width: CHEVRON, height: CHEVRON }}
          aria-expanded={!node.collapsed}
          aria-label={action === "focus" ? `Focus on ${node.name}` : action === "explore" ? `Explore ${node.name}` : node.collapsed ? `Expand ${node.name}` : `Collapse ${node.name}`}
          onClick={actions[action]}
        >
          <Codicon name="chevron-right" className={cn("motion-safe:transition-transform", !node.collapsed && "rotate-90")} />
        </Button>
      ) : (
        <span className="flex-none" style={{ width: CHEVRON }} />
      )}
      <span className="flex flex-none items-center justify-center" style={{ color, width: KIND_ICON }}>
        <Codicon name={icon} />
      </span>
      {changed && (
        <span className="h-1.5 w-1.5 flex-none rounded-full" style={{ background: "var(--vscode-gitDecoration-modifiedResourceForeground, currentColor)" }} title="The draft has changes that are not saved" />
      )}
      <span className={cn("min-w-0 flex-1 truncate text-[13px] font-semibold", removed && "line-through opacity-70")} title={node.role === "call" ? node.name : title(node.name)}>
        {node.role === "call" ? node.name : title(node.name)}
      </span>
      {ghost ? <GhostStrip /> : <ActionStrip node={node} contextId={contextId} focusRoot={focusRoot} selected={selected} edit={edit} />}
    </div>
  );
}
