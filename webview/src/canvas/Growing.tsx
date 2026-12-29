// Draws what `growth.ts` decides. The cards and edges of the layout are in React Flow's store at their final places. A card that glides or comes in is displaced from there by the
// individual `translate` property (and `opacity`) set on React Flow's own element for the node, in a layout effect, so the first paint already has it. An edge is drawn between the cards
// as they are drawn now, clipped to the part drawn so far. Everything is read from one clock, so a card that `onlyRenderVisibleElements` mounts anew in the middle of a motion joins it,
// and one that comes back later finds no plan and plays nothing.

import { BaseEdge, type EdgeProps, type Node, type NodeProps, getBezierPath, useStore } from "@xyflow/react";
import { createContext, memo, useContext, useId, useLayoutEffect, useRef } from "react";
import { create } from "zustand";

import { NodeCard } from "../node-card/NodeCard.tsx";
import { type Growth, cardAt, lineAt } from "./growth.ts";
import type { Placed } from "./layout.ts";

/** A plan that is running: it started at `t0` (performance.now()). */
export type Running = { plan: Growth; t0: number };

export const GrowthContext = createContext<Running | null>(null);

/** The clock, ticked by Canvas while a plan runs. Only a card or edge the plan moves listens to it, so nothing else is drawn again for a frame. */
export const useClock = create<{ now: number }>(() => ({ now: 0 }));

/** Whether the plan moves this card or the line into it. */
const moves = (run: Running | null, id: string): run is Running => run !== null && (run.plan.glide.has(id) || run.plan.enter.has(id) || run.plan.carry.has(id));

/** Where a card is drawn now, as a displacement from where the store has it, and its opacity: null when the plan does not move it. */
function displaced(run: Running | null, id: string, now: number, at: { x: number; y: number }): { dx: number; dy: number; opacity: number } | null {
  if (!moves(run, id)) return null;
  const spot = cardAt(run.plan, id, Math.max(0, now - run.t0));
  return spot && { dx: spot.x - at.x, dy: spot.y - at.y, opacity: spot.opacity };
}

/**
 * The card, drawn where the plan has it. The displacement is on React Flow's own element for the node (the individual `translate` property, which adds to its `transform`), not on something
 * inside it: React Flow measures where the handles are relative to that element, and a handle displaced inside it would be measured, and every edge attached, at the wrong place for good.
 * The store may still hold the old place for a frame or the new one: the displacement is made from whichever it holds.
 */
export const MovingCard = memo(function MovingCard(props: NodeProps<Node<Placed>>) {
  const run = useContext(GrowthContext);
  const now = useClock((s) => (moves(run, props.id) ? s.now : 0));
  const d = displaced(run, props.id, now, { x: props.positionAbsoluteX, y: props.positionAbsoluteY });
  const marker = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const el = marker.current?.closest<HTMLElement>(".react-flow__node");
    if (!el) return;
    el.style.translate = d ? `${d.dx}px ${d.dy}px` : "";
    el.style.opacity = d ? String(d.opacity) : "";
  });
  useLayoutEffect(() => {
    const el = marker.current?.closest<HTMLElement>(".react-flow__node");
    return () => {
      if (el) el.style.translate = el.style.opacity = "";
    };
  }, []);
  return (
    <div ref={marker} style={{ display: "contents" }}>
      <NodeCard {...props} />
    </div>
  );
});

/** A line between two cards as they are drawn now; a new one is drawn from its caller towards its card (a clip that opens from left to right, so a dashed line stays dashed). */
export function MotionEdge({ id, source, target, sourceX, sourceY, targetX, targetY, sourcePosition, targetPosition }: EdgeProps) {
  const run = useContext(GrowthContext);
  const part = moves(run, source) || moves(run, target);
  const now = useClock((s) => (part ? s.now : 0));
  const storeX = (n: string) => (s: { nodeLookup: Map<string, { internals: { positionAbsolute: { x: number; y: number } } }> }) => (part ? s.nodeLookup.get(n)?.internals.positionAbsolute.x ?? 0 : 0);
  const storeY = (n: string) => (s: { nodeLookup: Map<string, { internals: { positionAbsolute: { x: number; y: number } } }> }) => (part ? s.nodeLookup.get(n)?.internals.positionAbsolute.y ?? 0 : 0);
  const sx0 = useStore(storeX(source));
  const sy0 = useStore(storeY(source));
  const tx0 = useStore(storeX(target));
  const ty0 = useStore(storeY(target));
  const clip = useId();
  const a = part ? displaced(run, source, now, { x: sx0, y: sy0 }) : null;
  const b = part ? displaced(run, target, now, { x: tx0, y: ty0 }) : null;
  const sx = sourceX + (a?.dx ?? 0);
  const sy = sourceY + (a?.dy ?? 0);
  const tx = targetX + (b?.dx ?? 0);
  const ty = targetY + (b?.dy ?? 0);
  const [path] = getBezierPath({ sourceX: sx, sourceY: sy, sourcePosition, targetX: tx, targetY: ty, targetPosition });
  const drawn = part ? lineAt(run!.plan, target, Math.max(0, now - run!.t0)) : 1;
  if (drawn >= 1) return <BaseEdge id={id} path={path} />;
  const top = Math.min(sy, ty) - 6;
  return (
    <>
      <clipPath id={clip}>
        <rect x={sx - 6} y={top} width={Math.max(0, (tx - sx + 12) * drawn)} height={Math.abs(ty - sy) + 12} />
      </clipPath>
      <g clipPath={`url(#${clip})`}>
        <BaseEdge id={id} path={path} />
      </g>
    </>
  );
}
