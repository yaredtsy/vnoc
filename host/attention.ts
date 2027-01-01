import { type LostIdRow, type NotReadRow, lostIdRows, notReadRows } from "@vnoc/shared/attention.ts";
import type { MissingNode, Problem, StructureResult } from "@vnoc/shared/messages";

import { Signal } from "./signal.ts";

// NEEDS ATTENTION, as data: what V-NOC found wrong. Four groups: documented nodes the code no longer matches (Missing), files or IDs to look at (Problems), nodes whose `ID:` line
// was lost (ID lost), and what was not read (files the driver failed on, a structure cut at the file limit). It is there only while it has rows (`vnoc.hasAttention`). A Missing node is
// not in the tree, so nothing here touches the session; a node with its ID lost is in the tree, and clicking it goes where a click in the sidebar goes. A side only draws what `drawRow`
// says, and a click or a menu entry sends the row back.

type Which = "missing" | "problems" | "lostId" | "notRead";
const TITLES: Record<Which, string> = { missing: "Missing", problems: "Problems", lostId: "ID lost", notRead: "Not read" };

export type AttentionRow =
  | { row: "group"; which: Which; count: number }
  | { row: "missing"; node: MissingNode }
  | { row: "problem"; problem: Problem }
  | { row: "lostId"; item: LostIdRow }
  | { row: "notRead"; item: NotReadRow };

/** How a row is drawn. */
export interface DrawnRow {
  /** tells a redraw which row this was, so that it stays open and selected; a problem has none */
  id?: string;
  label: string;
  description?: string;
  /** a codicon's name */
  icon?: string;
  tooltip?: string;
  /** what the menus' `when` reads of the row (`viewItem`) */
  context: string;
  /** a row with rows below it, drawn open */
  group: boolean;
  /** what a click does: a command, which is given the row */
  open?: { command: string; title: string };
}

const ICONS: Record<string, string> = { function: "symbol-function", class: "symbol-class", file: "file", folder: "folder" };

const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;

export function drawRow(row: AttentionRow): DrawnRow {
  switch (row.row) {
    case "group":
      return { id: `group:${row.which}`, label: `${TITLES[row.which]} (${row.count})`, context: `${row.which}Group`, group: true };
    case "missing": {
      const m = row.node;
      // a def shows its name and where it was; a file or a folder shows its path and what it was
      const isDef = m.qualname !== "";
      return {
        id: `missing:${m.id}`,
        label: isDef ? m.qualname : m.path,
        description: [isDef ? m.path : m.kind, plural(m.docs, "doc")].filter(Boolean).join(" · "),
        icon: (m.kind && ICONS[m.kind]) || (isDef ? "symbol-function" : "question"),
        // a node a tour gave an ID to has no docs: there is nothing to keep, and Remove cleans up its `node.toml`
        tooltip: `${isDef ? `${m.path}::${m.qualname}` : m.path} is not in the code any more. ${m.docs === 0 ? "It has no docs. Remove cleans it up." : "Its docs are kept."}`,
        context: "missing",
        group: false,
        open: { command: "vnoc.openMissingDocs", title: "Open Docs" },
      };
    }
    case "lostId": {
      const l = row.item;
      // the node is in the tree: a click goes where a click on it in the sidebar goes
      return { id: `lostId:${l.id}`, label: l.label, description: l.description, icon: ICONS[l.kind] ?? "symbol-function", tooltip: l.tooltip, context: "lostId", group: false, open: { command: "vnoc.open", title: "Open" } };
    }
    case "notRead": {
      const r = row.item;
      const drawn = { label: r.label, icon: "warning", tooltip: r.tooltip, group: false };
      return r.kind === "file"
        ? { ...drawn, id: `notRead:${r.path}`, description: r.reason, context: "notRead", open: { command: "vnoc.openNotRead", title: "Open File" } }
        : { ...drawn, id: "notRead:truncated", context: "notReadTruncated" };
    }
    case "problem":
      return {
        label: row.problem.text,
        icon: "warning",
        tooltip: row.problem.text,
        context: "problem",
        group: false,
        ...(row.problem.file ? { open: { command: "vnoc.openProblem", title: "Go There" } } : {}),
      };
  }
}

export class Attention {
  private readonly changed = new Signal<void>();
  /** Fires when what is shown is different. */
  readonly onChange = this.changed.on;

  private missing: MissingNode[] = [];
  private problems: Problem[] = [];
  private lostIds: LostIdRow[] = [];
  private notRead: NotReadRow[] = [];
  /** one row object per entry, so the tree keeps its open groups and its selection across a redraw of equal data */
  private readonly groups: Record<Which, AttentionRow> = {
    missing: { row: "group", which: "missing", count: 0 },
    problems: { row: "group", which: "problems", count: 0 },
    lostId: { row: "group", which: "lostId", count: 0 },
    notRead: { row: "group", which: "notRead", count: 0 },
  };

  /** A new structure arrived. Changes only when what is shown is different. Returns whether it was. */
  update(structure: Pick<StructureResult, "missing" | "problems" | "lost_markers" | "failed" | "truncated" | "stats">): boolean {
    const notRead = notReadRows(structure);
    const lostIds = lostIdRows(structure);
    const same = JSON.stringify([structure.missing, structure.problems, lostIds, notRead]) === JSON.stringify([this.missing, this.problems, this.lostIds, this.notRead]);
    if (same) return false;
    this.missing = structure.missing;
    this.problems = structure.problems;
    this.lostIds = lostIds;
    this.notRead = notRead;
    this.groups.missing = { row: "group", which: "missing", count: this.missing.length };
    this.groups.problems = { row: "group", which: "problems", count: this.problems.length };
    this.groups.lostId = { row: "group", which: "lostId", count: this.lostIds.length };
    this.groups.notRead = { row: "group", which: "notRead", count: this.notRead.length };
    this.changed.fire();
    return true;
  }

  get hasMissing(): boolean {
    return this.missing.length > 0;
  }

  get hasAttention(): boolean {
    return this.missing.length + this.problems.length + this.lostIds.length + this.notRead.length > 0;
  }

  /** The groups that have rows, or the rows of one. */
  children(row?: AttentionRow): AttentionRow[] {
    if (!row) {
      return [
        this.missing.length > 0 ? this.groups.missing : [],
        this.problems.length > 0 ? this.groups.problems : [],
        this.lostIds.length > 0 ? this.groups.lostId : [],
        this.notRead.length > 0 ? this.groups.notRead : [],
      ].flat();
    }
    if (row.row !== "group") return [];
    if (row.which === "missing") return this.missing.map((node) => ({ row: "missing" as const, node }));
    if (row.which === "problems") return this.problems.map((problem) => ({ row: "problem" as const, problem }));
    if (row.which === "lostId") return this.lostIds.map((item) => ({ row: "lostId" as const, item }));
    return this.notRead.map((item) => ({ row: "notRead" as const, item }));
  }

  /** The problem of the rows that is this one. What a page sends back is looked up here: a problem names a file anywhere on the disk. */
  problem(asked: Problem): Problem | undefined {
    return this.problems.find((p) => p.file === asked.file && p.line === asked.line && p.text === asked.text);
  }

  /**
   * What the window suite looks at: the Missing IDs, the Problems, the keys of the ID lost rows, the labels of the Not read rows, whether the view is shown, and
   * what is drawn: each group's title with its rows' labels.
   */
  snapshot(): { missing: string[]; problems: Problem[]; lostIds: string[]; notRead: string[]; hasAttention: boolean; groups: Record<string, string[]> } {
    const label = (row: AttentionRow) => drawRow(row).label;
    const groups = Object.fromEntries(this.children().map((group) => [label(group), this.children(group).map(label)]));
    return { missing: this.missing.map((m) => m.id), problems: this.problems, lostIds: this.lostIds.map((r) => r.key), notRead: this.notRead.map((r) => r.label), hasAttention: this.hasAttention, groups };
  }
}
