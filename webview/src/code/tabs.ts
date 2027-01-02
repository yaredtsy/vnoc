// The tabs of the code editor of the browser (docs/38-standalone/04-the-shell.md §5): one for each node that is open. Pure: which tab a node gets, which is kept,
// which can be closed and which comes next. A tab is known by what a draft of it is held by: the node's key, or the file's path.

export interface Tab {
  key: string;
  /** its file */
  path: string;
  name: string;
  /** false: the next node takes its place (its name is in italics) */
  kept: boolean;
}

export interface Tabs {
  list: readonly Tab[];
  /** the key of the one whose node is on the screen */
  front: string | null;
  /** the keys of the tabs, the one used last at the end */
  used: readonly string[];
}

export const NO_TABS: Tabs = { list: [], front: null, used: [] };

type Drafted = (key: string) => boolean;

/** The model of a node's or a file's key: a file that has a node and one that has none are the same. */
export const modelOf = (key: string): string => (key.includes("::") ? key : `file:${key}`);

/** A name for a key that no node has now: the last part of its name, or the file's. */
export const nameOf = (key: string): string => {
  const at = key.indexOf("::");
  if (at < 0) return key.slice(key.lastIndexOf("/") + 1);
  return key.slice(at + 2).split(/::|\./).pop()!;
};

const replaced = (list: readonly Tab[], at: number, tab: Tab): Tab[] => list.map((t, i) => (i === at ? tab : t));

const lastUsed = (used: readonly string[], key: string) => [...used.filter((k) => k !== key), key];

/** A node comes on the screen: its tab, else the one that is not kept becomes it, else a new one beside the one in front. */
export function shownTab(tabs: Tabs, { key, path, name }: Omit<Tab, "kept">, drafted: Drafted): Tabs {
  const at = tabs.list.findIndex((t) => t.key === key);
  if (at >= 0) {
    const tab = tabs.list[at];
    if (tabs.front === key && tab.name === name && tab.path === path) return tabs;
    return { list: replaced(tabs.list, at, { ...tab, path, name }), front: key, used: lastUsed(tabs.used, key) };
  }
  const tab: Tab = { key, path, name, kept: drafted(key) };
  const reused = tabs.list.findIndex((t) => !t.kept && !drafted(t.key));
  if (reused >= 0) return { list: replaced(tabs.list, reused, tab), front: key, used: lastUsed(tabs.used.filter((k) => k !== tabs.list[reused].key), key) };
  const beside = tabs.list.findIndex((t) => t.key === tabs.front);
  const after = beside < 0 ? tabs.list.length : beside + 1;
  const list = [...tabs.list.slice(0, after), tab, ...tabs.list.slice(after)];
  return { list, front: key, used: lastUsed(tabs.used, key) };
}

/** Typing in it, or a double click: the tab stays. */
export function keptTab(tabs: Tabs, key: string): Tabs {
  const at = tabs.list.findIndex((t) => t.key === key && !t.kept);
  return at < 0 ? tabs : { ...tabs, list: replaced(tabs.list, at, { ...tabs.list[at], kept: true }) };
}

/** Closed. One with a draft stays: *Save* or *Discard* first. When the one in front is closed, the one used before it comes. */
export function closedTab(tabs: Tabs, key: string, drafted: Drafted): Tabs {
  if (drafted(key) || !tabs.list.some((t) => t.key === key)) return tabs;
  const used = tabs.used.filter((k) => k !== key);
  const list = tabs.list.filter((t) => t.key !== key);
  return { list, used, front: tabs.front === key ? (used.at(-1) ?? null) : tabs.front };
}

/** A node has another key (its own save renamed it): its tab goes on under it, where it was. */
export function renamedTab(tabs: Tabs, from: string, to: string, name: string, drafted: Drafted): Tabs {
  const old = tabs.list.find((t) => t.key === from);
  if (!old) return tabs;
  const other = tabs.list.some((t) => t.key === to);
  if (other && (drafted(to) || drafted(from))) return tabs; // two drafts: both tabs stay
  const list = tabs.list.filter((t) => t.key !== to).map((t) => (t.key === from ? { ...t, key: to, name } : t));
  const used = tabs.used.filter((k) => k !== to).map((k) => (k === from ? to : k));
  return { list, used, front: tabs.front === from ? to : tabs.front };
}

/** A draft has its tab, and it is kept: also one that came from the server's copy. Which is in front stays. */
export function draftTabs(tabs: Tabs, drafts: readonly { key: string; path: string }[]): Tabs {
  let out = tabs;
  for (const { key, path } of drafts) {
    if (out.list.some((t) => t.key === key)) out = keptTab(out, key);
    else out = { list: [...out.list, { key, path, name: nameOf(key), kept: true }], front: out.front, used: [key, ...out.used] };
  }
  return out;
}

/** What was kept in the page's state, as far as it reads. */
export function restoreTabs(saved: unknown): Tabs {
  const held = saved as Partial<Tabs> | null | undefined;
  if (!held || !Array.isArray(held.list) || !Array.isArray(held.used)) return NO_TABS;
  const list = held.list.filter((t) => typeof t?.key === "string" && typeof t.path === "string" && typeof t.name === "string");
  const there = (k: unknown): k is string => list.some((t) => t.key === k);
  return { list: list.map((t) => ({ key: t.key, path: t.path, name: t.name, kept: t.kept === true })), front: there(held.front) ? held.front : null, used: held.used.filter(there) };
}
