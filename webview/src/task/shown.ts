// What the window suite reads of a row's width (docs/29-tasks/screens/02 §4: *the name comes first*): which part of a row's name is on screen, as drawn. The suite cannot look at the page, so the page says it,
// measured from the page as laid out and not from what the components mean to do.

/** How a row was drawn: the characters of its name or title that show (an ellipsis takes the room of the last), and whether its bar and its right side are on screen. */
export interface RowShown {
  name: string;
  bar: boolean;
  right: string | null;
}

/** The text node that holds the name: a node's name is the one in the editor's font, a title is the line's own text. */
function nameText(line: Element): Text | null {
  const holder = line.querySelector("[data-mono]") ?? line;
  const walker = document.createTreeWalker(holder, NodeFilter.SHOW_TEXT);
  return walker.nextNode() as Text | null;
}

/** The characters of `text` laid out inside `box` and inside `row` (what is past the row's edge is not on screen: the tree clips it); when the text is cut, the room an ellipsis takes is not counted. */
function fitting(text: Text, box: Element, row: Element): string {
  const all = text.data;
  const edge = Math.min(box.getBoundingClientRect().right, row.getBoundingClientRect().right);
  const range = document.createRange();
  const cut = box.scrollWidth > box.clientWidth || box.getBoundingClientRect().right > edge;
  let room = edge;
  if (cut) {
    const probe = document.createElement("span");
    probe.textContent = "…";
    text.parentElement?.appendChild(probe);
    room -= probe.getBoundingClientRect().width;
    probe.remove();
  }
  let count = 0;
  for (let i = 0; i < all.length; i++) {
    range.setStart(text, i);
    range.setEnd(text, i + 1);
    const rect = range.getBoundingClientRect();
    if (rect.width > 0 && rect.right > room + 0.5) break;
    count = i + 1;
  }
  return cut ? all.slice(0, count) : all;
}

/** The row's name as it shows, its bar (drawn: it takes room) and its right side (the text that shows of it). */
export function rowShown(row: Element): RowShown {
  const line = row.querySelector("[data-part=line]");
  const text = line && nameText(line);
  const box = line && (line.querySelector("[data-mono]") ?? line);
  const bar = row.querySelector("[data-part=bar]");
  const right = row.querySelector("[data-part=right]");
  const rightText = right?.firstChild?.nodeType === Node.TEXT_NODE ? (right.firstChild as Text) : null;
  return {
    name: text && box ? fitting(text, box, row) : "",
    bar: bar !== null && bar.getBoundingClientRect().width > 0,
    right: right === null ? null : rightText ? fitting(rightText, right, row) : (right.textContent ?? ""),
  };
}
