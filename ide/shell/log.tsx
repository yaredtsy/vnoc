import { useEffect, useRef, useState } from "react";

import { keys, useKeyboard } from "./dialogs.tsx";

// *Show Log* (docs/38-standalone/04-the-shell.md §2): the project's last lines as text, at the end of them.

export function Log({ text, close }: { text: string; close(): void }) {
  const first = useRef<HTMLButtonElement>(null);
  useKeyboard(first);
  const lines = useRef<HTMLPreElement>(null);
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    setCopied(false);
    if (lines.current) lines.current.scrollTop = lines.current.scrollHeight;
  }, [text]);

  /** A browser that refuses the clipboard: the lines are selected, for the person to copy. */
  const select = () => window.getSelection()?.selectAllChildren(lines.current!);
  const copy = () => {
    // `?.`: a page that is not at 127.0.0.1 or https has no clipboard at all
    const done = navigator.clipboard?.writeText(text);
    if (done) done.then(() => setCopied(true), select);
    else select();
  };

  return (
    <div className="backdrop">
      <div className="modal log" role="dialog" aria-modal="true" aria-labelledby="log-title" onKeyDown={keys(close)}>
        <h2 id="log-title">Log</h2>
        <pre ref={lines} tabIndex={0}>
          {text}
        </pre>
        <div className="buttons">
          <button className="secondary" onClick={copy}>
            {copied ? "Copied" : "Copy"}
          </button>
          <button ref={first} onClick={close}>
            Close
          </button>
        </div>
      </div>
    </div>
  );
}
