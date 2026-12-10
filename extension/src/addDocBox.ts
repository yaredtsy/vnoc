import type { DocFormat } from "@vnoc/shared/docFormat.ts";

// What "Add doc" says in its title box, for each kind of doc, and where the cursor starts in the new file (docs/36-html-docs.md §3). Pure: no `vscode`, so
// the words are tested; `addDoc.ts` puts them in a VS Code input box. The box has one button that switches the kind, and a note is the default every time.

/** What the box shows for one kind. `icon` is the id of a codicon (`$(browser)`); the button shows the kind it would switch to. */
export interface AddDocBox {
  title: string;
  prompt: string;
  /** the button's tooltip: it says what a click does, so it names the other kind */
  tooltip: string;
  icon: string;
}

/** The message under the box when the title is empty (Enter and typing both say it). */
export const NEEDS_A_TITLE = "A doc needs a title";

/** The kind a click on the box's button switches to. */
export const otherKind = (kind: DocFormat): DocFormat => (kind === "md" ? "html" : "md");

/**
 * The title rule of docs/39 §1, the same as the core's `title_without_ending`: the value is trimmed, an ending `.html` or `.md` (any case) is taken off
 * once and what is left is trimmed again. An ending decides the kind; without one `button` (the kind the box's button is on) does. `title` may be empty:
 * the box says "A doc needs a title" then.
 */
export function resolveTitle(value: string, button: DocFormat): { title: string; kind: DocFormat; ending: boolean } {
  const trimmed = value.trim();
  const lower = trimmed.toLowerCase();
  for (const [ending, kind] of [
    [".html", "html"],
    [".md", "md"],
  ] as const) {
    if (lower.endsWith(ending)) return { title: trimmed.slice(0, trimmed.length - ending.length).trim(), kind, ending: true };
  }
  return { title: trimmed, kind: button, ending: false };
}

/** The box for `kind`, for the node called `name`. */
export function addDocBox(kind: DocFormat, name: string): AddDocBox {
  return kind === "md"
    ? { title: "Add doc: Markdown note", prompt: `Title of the new doc for ${name}. End it with .html for an HTML page.`, tooltip: "Write an HTML page instead", icon: "browser" }
    : { title: "Add doc: HTML page", prompt: `Title of the new HTML page for ${name}.`, tooltip: "Write a Markdown note instead", icon: "markdown" };
}

/** The line a note's cursor starts on: under the `# Title` heading (the frontmatter takes four lines). */
const FIRST_BODY_LINE = 5;

/**
 * The 0-based line the new doc's cursor starts on, for the text the core wrote. A note: under its heading, as it always was. A page: the line after the first
 * one that has `<h1` (the starter page's heading), else the first line after the frontmatter. Never past the last line.
 */
export function startLine(kind: DocFormat, text: string): number {
  const lines = text.split(/\r?\n/);
  const last = Math.max(0, lines.length - 1);
  if (kind === "md") return Math.min(FIRST_BODY_LINE, last);
  let after = 0;
  if (lines[0] === "---") {
    const close = lines.indexOf("---", 1);
    if (close > 0) after = close + 1;
  }
  const heading = lines.findIndex((line, at) => at >= after && line.includes("<h1"));
  return Math.min(heading >= 0 ? heading + 1 : after, last);
}
