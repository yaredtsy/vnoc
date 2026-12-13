// Which of the text a panel draws is in the editor's font (docs/29-tasks/screens/02 §4: *words are in the window's font; only addresses, commands and ids are in the editor's font*). The window suite cannot
// look at the page, so the panel says it: every element with text of its own whose computed font is the editor's, read from the page as drawn and not from what the components mean to do.

/** The text of each element under `root` that is set in the editor's font. */
export function monoTexts(root: Element): string[] {
  const probe = document.createElement("span");
  probe.style.fontFamily = "var(--editor-font)";
  root.appendChild(probe);
  const editor = getComputedStyle(probe).fontFamily;
  probe.remove();
  const found: string[] = [];
  for (const el of Array.from(root.querySelectorAll("*"))) {
    const own = [...Array.from(el.childNodes)]
      .filter((n) => n.nodeType === Node.TEXT_NODE)
      .map((n) => n.textContent ?? "")
      .join("")
      .trim();
    if (own !== "" && getComputedStyle(el).fontFamily === editor) found.push(own);
  }
  return found;
}
