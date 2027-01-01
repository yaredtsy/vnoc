// `data-vscode-context`, as VS Code reads it on a right-click: from the element up, the nearest wins for each key. Used in the frames (`bridge.ts`).

interface Held {
  getAttribute(name: string): string | null;
  parentElement: Held | null;
}

export const ATTRIBUTE = "data-vscode-context";

/** What the element and those above it say of themselves, or `null` when none says anything. */
export function contextOf(element: Held | null): Record<string, unknown> | null {
  const found: object[] = [];
  for (let e = element; e; e = e.parentElement) {
    const text = e.getAttribute(ATTRIBUTE);
    if (text === null) continue;
    try {
      found.push(JSON.parse(text) as object);
    } catch {
      // not a context
    }
  }
  return found.length === 0 ? null : (Object.assign({}, ...found.reverse()) as Record<string, unknown>);
}
