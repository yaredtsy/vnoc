import { type KeyboardEvent, type PointerEvent, useRef } from "react";

import { LEAST, type Widths } from "./widths.ts";

// The line between two panes, which moves: dragged, or by the arrow keys. A double click puts the pane back to its width. While it is dragged the
// frames take no mouse (`.dragging`), or the pointer would be lost in one of them.

export interface DividerProps {
  /** the pane whose width it sets: the sidebar is before it, the docs page after it */
  pane: keyof Widths;
  label: string;
  width: number;
  /** `undefined`: the width a pane has by itself */
  set(width: number | undefined): void;
  dragging(is: boolean): void;
}

const STEP = 16;

export function Divider({ pane, label, width, set, dragging }: DividerProps) {
  const held = useRef<{ x: number; width: number; most: number } | null>(null);
  /** a move to the right makes the sidebar wider, and the docs page narrower */
  const towards = pane === "side" ? 1 : -1;

  /** what the pane is now, which in a small window is less than what is kept, and the most it may be */
  const measure = (divider: HTMLElement) => {
    const beside = (pane === "side" ? divider.previousElementSibling : divider.nextElementSibling) as HTMLElement;
    const canvas = divider.parentElement!.querySelector<HTMLElement>("iframe.canvas")!;
    return { width: beside.offsetWidth, most: beside.offsetWidth + canvas.offsetWidth - LEAST.canvas };
  };
  const to = (wanted: number, most: number) => set(Math.max(LEAST[pane], Math.min(Math.round(wanted), most)));

  const end = () => {
    if (!held.current) return;
    held.current = null;
    dragging(false);
  };
  const onPointerDown = (e: PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    e.preventDefault();
    e.currentTarget.focus();
    e.currentTarget.setPointerCapture(e.pointerId);
    held.current = { x: e.clientX, ...measure(e.currentTarget) };
    dragging(true);
  };
  const onPointerMove = (e: PointerEvent<HTMLDivElement>) => {
    const from = held.current;
    // a click that does not move changes nothing
    if (from && e.clientX !== from.x) to(from.width + towards * (e.clientX - from.x), from.most);
  };
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
    e.preventDefault();
    const now = measure(e.currentTarget);
    to(now.width + towards * (e.key === "ArrowRight" ? STEP : -STEP), now.most);
  };

  return (
    <div
      className="divider"
      role="separator"
      aria-orientation="vertical"
      aria-label={label}
      aria-valuenow={width}
      aria-valuemin={LEAST[pane]}
      data-pane={pane}
      tabIndex={0}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={end}
      onLostPointerCapture={end}
      onDoubleClick={() => set(undefined)}
      onKeyDown={onKeyDown}
    />
  );
}
