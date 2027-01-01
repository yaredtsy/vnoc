import { Fragment, type KeyboardEvent, useEffect, useLayoutEffect, useRef, useState } from "react";

import type { MenuItem } from "./entries.ts";
import { Icon } from "./icon.tsx";

// The menu of a right-click, of the menu key and of a `⋯`. While it is open a clear sheet lies over the whole window, so that a click in any frame
// closes it. It takes the keyboard and gives it back to where it came from.

export interface OpenMenu {
  /** what was clicked, in the window */
  x: number;
  y: number;
  /** each group has a line between it and the next */
  groups: MenuItem[][];
  /** what the page said of the thing that was clicked, or the row: the entry is given it */
  argument: unknown;
  /** what has the keyboard again when the menu closes */
  from: HTMLElement | null;
  /** for a menu that is not of the extension's table: what its entry does */
  choose?(command: string): void;
}

const MARGIN = 4;

export function Menu({ menu, choose, close }: { menu: OpenMenu; choose(command: string, argument: unknown): void; close(): void }) {
  const box = useRef<HTMLDivElement>(null);
  const [at, setAt] = useState({ left: menu.x, top: menu.y });

  // inside the window, wherever the click was
  useLayoutEffect(() => {
    const { width, height } = box.current!.getBoundingClientRect();
    const fit = (want: number, size: number, room: number) => Math.max(MARGIN, Math.min(want, room - size - MARGIN));
    setAt({ left: fit(menu.x, width, window.innerWidth), top: fit(menu.y, height, window.innerHeight) });
  }, [menu]);

  useEffect(() => {
    box.current!.focus();
    window.addEventListener("resize", close);
    return () => window.removeEventListener("resize", close);
  }, [menu, close]);

  const done = () => {
    close();
    if (menu.from?.isConnected) menu.from.focus();
  };
  const run = (command: string) => {
    done(); // first, so that what the entry opens has the keyboard from where it was
    if (menu.choose) menu.choose(command);
    else choose(command, menu.argument);
  };

  const onKeyDown = (e: KeyboardEvent) => {
    const items = [...box.current!.querySelectorAll<HTMLElement>('[role="menuitem"]')];
    const here = items.indexOf(document.activeElement as HTMLElement);
    const to = e.key === "ArrowDown" ? here + 1 : e.key === "ArrowUp" ? (here < 0 ? items.length - 1 : here - 1) : e.key === "Home" ? 0 : e.key === "End" ? items.length - 1 : null;
    if (to !== null) {
      e.preventDefault();
      items[(to + items.length) % items.length]?.focus();
    } else if (e.key === "Escape" || e.key === "Tab") {
      e.preventDefault();
      done();
    }
  };

  return (
    <div
      className="sheet"
      onMouseDown={(e) => {
        if (e.target !== e.currentTarget) return;
        e.preventDefault();
        done();
      }}
      onContextMenu={(e) => {
        e.preventDefault();
        if (e.target === e.currentTarget) done();
      }}
    >
      <div ref={box} className="menu" role="menu" tabIndex={-1} style={at} onKeyDown={onKeyDown}>
        {menu.groups.map((group, n) => (
          <Fragment key={n}>
            {n > 0 && <div role="separator" />}
            {group.map((item) => (
              <button key={item.command} role="menuitem" tabIndex={-1} data-command={item.command} onMouseEnter={(e) => e.currentTarget.focus()} onClick={() => run(item.command)}>
                {item.icon !== undefined && <Icon name={item.icon} />}
                <span>{item.title}</span>
              </button>
            ))}
          </Fragment>
        ))}
      </div>
    </div>
  );
}
