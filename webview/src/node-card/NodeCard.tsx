// The node card: header, meta line, code, calls, footer (docs/16-ui-redesign/04-node-cards.md). Each part is its own component, so this file is a layout.

import { Handle, type Node, type NodeProps, Position } from "@xyflow/react";
import { memo } from "react";

import { cn } from "@/lib/utils.ts";
import { type Placed, cardHeight, canOpen } from "../canvas/layout.ts";
import { useGhost, useOnCode } from "../state/onCode.ts";
import { lensOf } from "../state/planned.ts";
import { dispatch } from "../state/session.ts";
import { toursOf, useTourCounts } from "../state/tourCounts.ts";
import { cardLabel } from "./labels.ts";
import { KINDS } from "./kinds.ts";
import { nodeContext } from "./nodeContext.ts";
import { CallMeta } from "./CallMeta.tsx";
import { NodeCode } from "./NodeCode.tsx";
import { NodeFooter } from "./NodeFooter.tsx";
import { NodeHeader } from "./NodeHeader.tsx";
import { NodeMeta } from "./NodeMeta.tsx";
import { GhostFooter, GhostMeta, MarkList } from "./Planned.tsx";
import { SiteList } from "./SiteList.tsx";
import { useCardState } from "./useCardState.ts";
import "./node-card.css";

// memo: React Flow passes the same props to a card that did not change, and then the card is not drawn at all.
export const NodeCard = memo(function NodeCard({ data }: NodeProps<Node<Placed>>) {
  const { contextId, selected, focusRoot, cursor, revealed, highlighted, searchedOut } = useCardState(data.id, data.depth);
  const tours = useTourCounts((s) => (data.role === "node" ? toursOf(s.counts, data.key) : 0));
  // what the plan puts on the code: a node it will make is a dashed card (a file or a folder a dashed box); the selected task's lens lights its nodes, rings one, and dims the rest
  const ghost = useGhost(data.id);
  const lens = useOnCode((s) => lensOf(s.litIds, s.ring, data.id));
  const removed = useOnCode((s) => s.marks.get(data.id)?.removed === true);
  return (
    <div
      className={cn("node-card", ghost && "ghost", removed && "removed", ghost && (data.kind === "file" || data.kind === "folder") && "ghost-box", lens === "dim" && "lens-dim", lens === "ring" && "lens-ring", lens === "lit" && "lens-lit", data.role === "call" && "call", data.call?.look.unknown && "opacity-60", data.syntaxError && "broken", selected && "selected", highlighted && "highlighted", cursor && "cursor", revealed && "revealed", searchedOut && "searched-out")}
      // the stripe says what the node IS, never a state
      style={{ width: data.width, height: cardHeight(data), borderLeftColor: KINDS[data.kind].color }}
      aria-selected={selected}
      aria-label={cardLabel({ role: data.role, kind: data.kind, name: data.name, docs: data.docs, lines: data.call?.lines ?? [], unknown: data.call?.look.unknown === true, canOpen: canOpen(data), collapsed: data.collapsed, syntaxError: data.syntaxError }, { selected, cursor })}
      // a right-click selects the card first, so the ring shows what the menu is about (as in the Explorer); selecting never opens anything
      onContextMenu={() => dispatch({ type: "select", id: data.id }, contextId)}
      // VS Code's own right-click menu for a webview: the entries are in package.json (`webview/context`), shown when these keys match
      data-vscode-context={ghost ? undefined : nodeContext({ node: data, contextId, isFocusRoot: focusRoot, tours })}
      data-planned={ghost ? "" : undefined}
    >
      {/* the edges attach here; nobody connects nodes by hand, so the dots are invisible (node-card.css) */}
      <Handle type="target" position={Position.Left} isConnectable={false} />
      <NodeHeader node={data} contextId={contextId} focusRoot={focusRoot} selected={selected} />
      {data.role === "call" ? <CallMeta node={data} /> : ghost ? <GhostMeta ghost={ghost} /> : <NodeMeta node={data} />}
      {data.siteRows > 0 && <SiteList node={data} />}
      {data.taskRows > 0 && <MarkList node={data} />}
      {data.codeOpen && <NodeCode node={data} />}
      {ghost ? <GhostFooter ghost={ghost} /> : <NodeFooter node={data} contextId={contextId} />}
      <Handle type="source" position={Position.Right} isConnectable={false} />
    </div>
  );
});
