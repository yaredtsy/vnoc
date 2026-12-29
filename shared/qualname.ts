// The short name of a qualified name (docs/43-rust-driver.md §4.1): for a node the page or the host does not have. Where the node is at hand its own
// `name` is used. The core has the same rule (`crates/vnoc-domain/src/qualname.rs`), and both are tested against one table
// (`crates/vnoc-domain/tests/qualname_cases.json`).

/** The name without a trailing `#<digits>`: which same-named def of a file it is. */
const withoutOccurrence = (name: string): string => name.replace(/#[0-9]+$/, "");

const OPENS = "<([{";
const CLOSES: Record<string, string> = { ")": "(", "]": "[", "}": "{" };

/** Null when the brackets do not balance. */
function balancedPieces(name: string): string[] | null {
  const pieces: string[] = [];
  const open: string[] = [];
  let start = 0;
  for (let at = 0; at < name.length; at++) {
    if (at === start && name.startsWith("impl ", start)) break;
    const c = name[at];
    if (OPENS.includes(c)) open.push(c);
    else if (c in CLOSES) {
      if (open.pop() !== CLOSES[c]) return null;
    } else if (c === ">") {
      // `->` and `=>` close nothing, and a `>` closes only a `<` (`{N > 1}` is a comparison)
      if (name[at - 1] === "-" || name[at - 1] === "=") continue;
      if (open.length === 0) return null;
      if (open[open.length - 1] === "<") open.pop();
    } else if (open.length === 0 && (c === "." || name.startsWith("::", at))) {
      pieces.push(name.slice(start, at));
      start = at + (c === "." ? 1 : 2);
      at = start - 1;
    }
  }
  if (open.length > 0) return null;
  pieces.push(name.slice(start));
  return pieces;
}

function lastCut(name: string): string[] {
  const dot = name.lastIndexOf(".");
  const colons = name.lastIndexOf("::");
  if (dot < 0 && colons < 0) return [name];
  const [at, length] = dot > colons ? [dot, 1] : [colons, 2];
  return [name.slice(0, at), name.slice(at + length)];
}

/**
 * The pieces of a name, a trailing `#<digits>` dropped first: cut at each `.` and `::` that is not inside `<…>`, `(…)`, `[…]` or `{…}`. A piece that
 * starts with `impl ` is the last one and runs to the end. A name whose brackets do not balance is cut once, at its last `.` or `::`.
 */
export function namePieces(name: string): string[] {
  const whole = withoutOccurrence(name);
  return balancedPieces(whole) ?? lastCut(whole);
}

/** The last piece: `m` of `S::m`, `<S as a::T>::m` and `Order.m`; `impl T for S` whole. */
export function shortName(name: string): string {
  const pieces = namePieces(name);
  return pieces[pieces.length - 1];
}

/** A step between a function and what is declared in its body (Python's and TypeScript's `<locals>`, Rust's `{fn}`): nobody's name. */
const isStep = (piece: string): boolean => piece === "<locals>" || piece === "{fn}";

/** Whether this is the name of a def declared in a function's body. */
export const isNested = (name: string): boolean => namePieces(name).some(isStep);
