import { useEffect, useRef, useState } from "react";

import type { ListRow } from "../wire.ts";
import { type Line, type LineState, connect } from "./frames.ts";
import { NO_KEY_SENTENCE, Notice, STOPPED } from "./notice.tsx";

// The list of projects, at `/` (docs/38-standalone/01-for-the-user.md): a click opens one in this tab, and *Remove* is on a row whose folder is gone.

/** `opened today`, `opened Dec 29`, and the year when it is not this one. */
function opened(at: string): string {
  const date = new Date(at);
  if (Number.isNaN(date.getTime())) return "";
  const now = new Date();
  if (date.toDateString() === now.toDateString()) return "opened today";
  const year = date.getFullYear() === now.getFullYear() ? {} : ({ year: "numeric" } as const);
  return `opened ${date.toLocaleDateString("en-US", { month: "short", day: "numeric", ...year })}`;
}

export function List() {
  const [state, setState] = useState<LineState>("connecting");
  /** `null` until the server has sent them */
  const [rows, setRows] = useState<ListRow[] | null>(null);
  const line = useRef<Line | null>(null);

  useEffect(() => {
    document.title = "V-NOC";
    line.current ??= connect(`ws://${location.host}/socket`, {
      state: setState,
      projects: (next) => {
        setState("open");
        setRows(next);
      },
    });
  }, []);

  if (state === "refused") return <Notice text={NO_KEY_SENTENCE} />;
  return (
    <>
      {rows !== null && (
        <div className="list">
          <h1>V-NOC</h1>
          <ul>
            {rows.map((row) => (
              <li key={row.id}>
                {row.found ? (
                  <a href={`/p/${row.id}/`}>
                    <span className="name">{row.name}</span>
                    <span className="path">{row.path}</span>
                    <span className="when">{opened(row.lastOpened)}</span>
                  </a>
                ) : (
                  <div>
                    <span className="name">{row.name}</span>
                    <span className="path">{row.path}</span>
                    <span className="when">not found</span>
                    <button onClick={() => line.current?.remove(row.id)}>Remove</button>
                  </div>
                )}
              </li>
            ))}
          </ul>
          <p>
            To add a project, run <code>vnoc ui</code> in its folder.
          </p>
        </div>
      )}
      {state === "lost" && <Notice text={STOPPED} />}
    </>
  );
}
