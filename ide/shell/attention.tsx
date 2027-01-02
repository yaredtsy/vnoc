import { type KeyboardEvent, type MouseEvent, useEffect, useRef, useState } from "react";

import type { AttentionNode } from "../wire.ts";
import type { MenuItem } from "./entries.ts";
import { Icon } from "./icon.tsx";

// Needs Attention, under the sidebar: VS Code's tree view of `host/attention.ts`'s rows. It is there only while it has rows. A click, a button and a menu
// entry send the row back, as VS Code gives it to the command.

export interface AttentionProps {
  rows: AttentionNode[];
  /** goes up each time a page asks for the view to be shown */
  asked: number;
  /** the buttons on a row */
  buttons(node: AttentionNode): MenuItem[];
  run(command: string, argument: unknown): void;
  rowMenu(node: AttentionNode, place: { x: number; y: number }, from: HTMLElement): void;
  titleMenu(from: HTMLElement): void;
}

const keyOf = (node: AttentionNode, at: number) => node.drawn.id ?? `${node.drawn.context}:${at}`;

export function Attention({ rows, asked, buttons, run, rowMenu, titleMenu }: AttentionProps) {
  const [open, setOpen] = useState(true);
  /** the groups that are closed, by id */
  const [folded, setFolded] = useState<ReadonlySet<string>>(new Set());
  const tree = useRef<HTMLDivElement>(null);
  const seen = useRef(asked);

  useEffect(() => {
    if (asked === seen.current) return;
    seen.current = asked;
    setOpen(true);
    // after the draw that opens it
    requestAnimationFrame(() => tree.current?.querySelector<HTMLElement>('[role="treeitem"]')?.focus());
  }, [asked]);

  const fold = (id: string, close: boolean) => setFolded((held) => new Set(close ? [...held, id] : [...held].filter((one) => one !== id)));

  const draw = (node: AttentionNode, at: number, level: number, first: boolean) => {
    const { drawn, row } = node;
    const id = keyOf(node, at);
    const closed = drawn.group && folded.has(id);
    const activate = () => {
      if (drawn.group) fold(id, !closed);
      else if (drawn.open) run(drawn.open.command, row);
    };
    const menuAt = (element: HTMLElement) => {
      const box = element.getBoundingClientRect();
      rowMenu(node, { x: box.left + 24, y: box.bottom }, element);
    };
    const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
      // a key on one of the row's buttons is the button's
      if (e.target !== e.currentTarget) return;
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        const all = [...tree.current!.querySelectorAll<HTMLElement>('[role="treeitem"]')];
        all[all.indexOf(e.currentTarget) + (e.key === "ArrowDown" ? 1 : -1)]?.focus();
      } else if (e.key === "Enter" || e.key === " ") activate();
      else if (drawn.group && (e.key === "ArrowLeft" || e.key === "ArrowRight")) fold(id, e.key === "ArrowLeft");
      // a Mac has no menu key, and its Shift+F10 asks for no menu
      else if (e.key === "ContextMenu" || (e.shiftKey && e.key === "F10")) menuAt(e.currentTarget);
      else return;
      e.preventDefault();
    };
    const onContextMenu = (e: MouseEvent<HTMLDivElement>) => {
      e.preventDefault();
      rowMenu(node, { x: e.clientX, y: e.clientY }, e.currentTarget);
    };
    return (
      <div key={id} role="none">
        <div
          role="treeitem"
          className={drawn.group ? "row group" : "row"}
          tabIndex={first ? 0 : -1}
          aria-level={level}
          aria-expanded={drawn.group ? !closed : undefined}
          title={drawn.tooltip}
          data-context={drawn.context}
          onClick={activate}
          onKeyDown={onKeyDown}
          onContextMenu={onContextMenu}
        >
          <Icon name={drawn.group ? (closed ? "chevron-right" : "chevron-down") : (drawn.icon ?? "circle-small")} />
          <span className="label">{drawn.label}</span>
          <span className="description">{drawn.description}</span>
          {buttons(node).map((item) => (
            <button
              key={item.command}
              className="inline"
              title={item.title}
              aria-label={item.title}
              data-command={item.command}
              onClick={(e) => {
                e.stopPropagation();
                run(item.command, row);
              }}
            >
              {item.icon === undefined ? item.title : <Icon name={item.icon} />}
            </button>
          ))}
        </div>
        {!closed && node.rows && <div role="group">{node.rows.map((one, n) => draw(one, n, level + 1, false))}</div>}
      </div>
    );
  };

  return (
    <section className="attention" aria-label="Needs Attention">
      <div className="head">
        <button className="icon fold" aria-expanded={open} onClick={() => setOpen(!open)}>
          <Icon name={open ? "chevron-down" : "chevron-right"} />
          <span className="title">Needs Attention</span>
          <span className="count">{rows.reduce((n, group) => n + (group.rows?.length ?? 1), 0)}</span>
        </button>
        <button className="icon" title="More Actions…" aria-label="More Actions: Needs Attention" data-more="vnoc.attention" onClick={(e) => titleMenu(e.currentTarget)}>
          <Icon name="ellipsis" />
        </button>
      </div>
      {open && (
        <div ref={tree} className="rows" role="tree" aria-label="Needs Attention">
          {rows.map((node, n) => draw(node, n, 1, n === 0))}
        </div>
      )}
    </section>
  );
}
