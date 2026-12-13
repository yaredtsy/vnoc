// How a long address or a long title is cut (docs/29-tasks/screens/02 §9): an address in the middle, so that its first folder and the node's own name stay (`blog/…/likes.py::save_like`); a title at its end. The
// whole text is always the tooltip. This is only how a field is drawn: what the text says is the core's.

/** An address cut in the middle to at most `max` characters: its first piece, `…`, and as much of its end as fits. Short enough, it is whole. */
export function cutMiddle(text: string, max: number): string {
  if (text.length <= max) return text;
  const [path, ...rest] = text.split("::");
  const name = rest.length > 0 ? `::${rest.join("::")}` : "";
  const pieces = path.split("/");
  if (pieces.length >= 3) {
    // the first folder, then as many pieces of the end as fit, with the name that came after the path
    const head = `${pieces[0]}/…/`;
    let tail = pieces[pieces.length - 1] + name;
    for (let at = pieces.length - 2; at > 0 && head.length + `${pieces[at]}/${tail}`.length <= max; at--) tail = `${pieces[at]}/${tail}`;
    if (head.length + tail.length <= max) return head + tail;
  }
  // no pieces to drop, or the end alone is too long: the characters, a third at the start and the rest at the end
  const keep = Math.max(2, max - 1);
  const start = Math.floor(keep / 3);
  return `${text.slice(0, start)}…${text.slice(text.length - (keep - start))}`;
}

/** A title cut at its end to at most `max` characters. */
export function cutEnd(text: string, max: number): string {
  return text.length <= max ? text : `${text.slice(0, Math.max(1, max - 1))}…`;
}
