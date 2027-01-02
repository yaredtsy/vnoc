// `⌃G`: a box for a line of the file, which is what an error message gives. Monaco's own counts from the top of the node.

import { useEffect, useRef, useState } from "react";

export function GoToLine({ first, last, go, close }: { first: number; last: number; go: (line: number) => Promise<string | undefined>; close: () => void }) {
  const [value, setValue] = useState("");
  const [problem, setProblem] = useState<string>();
  const box = useRef<HTMLInputElement>(null);
  useEffect(() => box.current?.focus(), []);

  const enter = async () => {
    const line = Number(value.trim());
    if (!Number.isInteger(line) || line < 1) return setProblem("A line is a number from 1.");
    const words = await go(line);
    if (words === undefined) close();
    else setProblem(words);
  };

  return (
    <div className="goto" role="dialog" aria-label="Go to line">
      <input
        ref={box}
        aria-label="Line of the file"
        placeholder={`Line of the file (this is ${first} to ${last})`}
        inputMode="numeric"
        value={value}
        onChange={(e) => {
          setValue(e.target.value);
          setProblem(undefined);
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter") void enter();
          else if (e.key === "Escape") close();
          else return;
          e.preventDefault();
          e.stopPropagation();
        }}
        onBlur={close}
      />
      {problem !== undefined && <p role="alert">{problem}</p>}
    </div>
  );
}
