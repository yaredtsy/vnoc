import { useEffect, useRef, useState } from "react";

import type { ListRow } from "../wire.ts";
import { type Line, type LineState, connect } from "./frames.ts";
import { Mark } from "./mark.tsx";
import { NO_KEY_SENTENCE, Notice, STOPPED } from "./notice.tsx";

// The list of projects, at `/` (docs/38-standalone/07-the-look.md §1): the mark, and a node for each project, joined to it by a line. A click opens one in this
// tab, *Remove* is on a node whose folder is gone, and the last node says how to add one. The nodes have one height, so the lines are drawn from their number:
// nothing is measured.

/** What a person runs in the folder of a project to add it. */
const COMMAND = "vnoc ui";
/** how long *Copy Command* says that it did */
const COPIED_MS = 2000;
/** A node's height and the room between two: those of shell.css. */
const NODE = 58;
const GAP = 12;
/** The room between the root and the nodes, which the lines cross. */
const ACROSS = 76;

/** `Opened today`, `Opened Dec 29`, and the year when it is not this one. */
function opened(at: string): string {
  const date = new Date(at);
  if (Number.isNaN(date.getTime())) return "";
  const now = new Date();
  if (date.toDateString() === now.toDateString()) return "Opened today";
  const year = date.getFullYear() === now.getFullYear() ? {} : ({ year: "numeric" } as const);
  return `Opened ${date.toLocaleDateString("en-US", { month: "short", day: "numeric", ...year })}`;
}

/** The line from the root to the node `at`, counted from 0: straight to the first one, which is as high as the root. */
function line(at: number): string {
  const from = NODE / 2;
  const to = from + at * (NODE + GAP);
  const bend = at === 0 ? `30,${from} 46,${to}` : `44,${from} 24,${to}`;
  return `M0,${from} C${bend} ${ACROSS},${to}`;
}

/** The lines of `count` projects and of the node that adds one. Those of `lit` are drawn last, so that no grey line is over them. */
function Lines({ count, lit }: { count: number; lit: readonly number[] }) {
  const all = Array.from({ length: count + 1 }, (_, at) => at);
  const order = [...all.filter((at) => !lit.includes(at)), ...all.filter((at) => lit.includes(at))];
  return (
    <svg className="edges" width={ACROSS} height={count * (NODE + GAP) + NODE} aria-hidden="true">
      {order.map((at) => (
        <path key={at} className={at === count ? "add" : lit.includes(at) ? "lit" : undefined} d={line(at)} />
      ))}
    </svg>
  );
}

/** The last node: a project is added by the command, which this copies. */
function Add({ first }: { first: boolean }) {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), COPIED_MS);
    return () => clearTimeout(timer);
  }, [copied]);
  return (
    <div className="node add">
      <span className="text">
        <span className="name">{first ? "Open your first project" : "Add a project"}</span>
        <span className="path">
          Run <code>{COMMAND}</code> in its folder
        </span>
      </span>
      {/* `?.`: a page that is not at 127.0.0.1 or https has no clipboard at all; the command is on the node to be read */}
      <button className="plain" onClick={() => void navigator.clipboard?.writeText(COMMAND).then(() => setCopied(true), () => {})}>
        {copied ? "Copied" : "Copy Command"}
      </button>
    </div>
  );
}

export function List() {
  const [state, setState] = useState<LineState>("connecting");
  /** `null` until the server has sent them */
  const [rows, setRows] = useState<ListRow[] | null>(null);
  /** the projects that are pointed at and focused, by id: their lines take the green */
  const [pointed, setPointed] = useState<string | null>(null);
  const [focused, setFocused] = useState<string | null>(null);
  const socket = useRef<Line | null>(null);

  useEffect(() => {
    document.title = "V-NOC";
    socket.current ??= connect(`ws://${location.host}/socket`, {
      state: setState,
      projects: (next) => {
        setState("open");
        setRows(next);
      },
    });
  }, []);

  if (state === "refused") return <Notice text={NO_KEY_SENTENCE} />;
  const lit = (rows ?? []).flatMap((row, at) => (row.found && (row.id === pointed || row.id === focused) ? [at] : []));
  return (
    <>
      {rows !== null && (
        <div className="list">
          <div className="tree">
            <h1>
              <Mark />
              V-NOC
            </h1>
            <Lines count={rows.length} lit={lit} />
            <ul>
              {rows.map((row) => {
                const text = (
                  <span className="text">
                    <span className="name">{row.name}</span>
                    <span className="path">{row.path}</span>
                  </span>
                );
                return (
                  <li key={row.id}>
                    {row.found ? (
                      <a
                        className="node"
                        href={`/p/${row.id}/`}
                        title={row.path}
                        onMouseEnter={() => setPointed(row.id)}
                        onMouseLeave={() => setPointed(null)}
                        onFocus={() => setFocused(row.id)}
                        onBlur={() => setFocused(null)}
                      >
                        {text}
                        <span className="when">{opened(row.lastOpened)}</span>
                      </a>
                    ) : (
                      <div className="node gone" title={row.path}>
                        {text}
                        <span className="when">Not found</span>
                        <button className="plain" onClick={() => socket.current?.remove(row.id)}>
                          Remove
                        </button>
                      </div>
                    )}
                  </li>
                );
              })}
            </ul>
            <Add first={rows.length === 0} />
          </div>
        </div>
      )}
      {state === "lost" && <Notice text={STOPPED} />}
    </>
  );
}
