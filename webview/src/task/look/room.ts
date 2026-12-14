// The least room a row keeps for its name (docs/29-tasks/screens/02 §4: *a name is never cut below 12 characters*; TK38a). A row that is too narrow gives up its other parts first (`TaskRow`).

/** The characters a name keeps: all of it when it has 12 or fewer, else 13: the twelfth and the ellipsis that says it was cut. */
export const keptChars = (name: string): number => (name.length <= 12 ? name.length : 13);

/**
 * The minimum width of the line that holds a name, from `--chars` (`keptChars`) set on the line, in `ch`: the width of a `0` in the line's own font (the editor's for a node, where every character is one). A node's name has
 * its icon (16 px) and a gap (4 px) before it, until the row is narrow enough to leave the icon out (`TaskRow`).
 */
export const ROOM = {
  text: "min-w-[calc(var(--chars)*1ch)]",
  node: "min-w-[calc(var(--chars)*1ch+20px)] @max-[240px]/row:min-w-[calc(var(--chars)*1ch)]",
};
