import { shownEntries } from "@vnoc/shared/when.ts";

// Which entries a menu shows: its `when` is true and the table has its name (docs/38-standalone/04-the-shell.md §3).

export interface MenuItem {
  command: string;
  title: string;
  /** a codicon's name */
  icon?: string;
  when?: string;
  group?: string;
}

export interface Menus {
  "webview/context": MenuItem[];
  "view/title": MenuItem[];
  "view/item/context": MenuItem[];
}

const groupName = (item: MenuItem) => (item.group ?? "").split("@")[0];

/** A group of a view's menus that VS Code draws as buttons, not in the menu: `inline` of a row, `navigation` of a title. */
export const isButtons = (group: MenuItem[]) => ["inline", "navigation"].includes(groupName(group[0]));

/** The entries to show, in their order, each group a list of its own: a line goes between two. */
export function groupsOf(menu: readonly MenuItem[], context: Record<string, unknown>, names: ReadonlySet<string>): MenuItem[][] {
  const groups: MenuItem[][] = [];
  for (const item of shownEntries(menu, context)) {
    if (!names.has(item.command!)) continue;
    const last = groups.at(-1);
    if (last && groupName(last[0]) === groupName(item)) last.push(item as MenuItem);
    else groups.push([item as MenuItem]);
  }
  return groups;
}
