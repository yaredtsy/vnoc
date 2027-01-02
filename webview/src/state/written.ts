// A file whose code is shown was written (`codeChanged`): what shows code of it reads it again. A change inside a function moves nothing, so the index says nothing
// of it; one that does move is said by the index too, and the read that follows its new range is the right one.

import { create } from "zustand";

import { on } from "../host.ts";

/** How long after a write the file is read again, so that an index that moved is there first: a range of before the write would show the wrong lines. */
export const INDEX_MS = 500;

/** for each path, a number that goes up when the file is to be read again */
export const useWritten = create<{ times: Readonly<Record<string, number>> }>(() => ({ times: {} }));

const waiting = new Set<string>();

on("codeChanged", ({ path }) => {
  // not started again by a later write: a file that is written all the time is still read
  if (waiting.has(path)) return;
  waiting.add(path);
  setTimeout(() => {
    waiting.delete(path);
    useWritten.setState(({ times }) => ({ times: { ...times, [path]: (times[path] ?? 0) + 1 } }));
  }, INDEX_MS);
});
