// The tabs as the page holds them (`tabs.ts` has the rules). Saved with the page's state (`state.ts`), and a draft always has its tab, whoever brought it.

import { create } from "zustand";

import { vscode } from "../host.ts";
import { useDrafts } from "../state/drafts.ts";
import { type Tabs, closedTab, draftTabs, keptTab, renamedTab, restoreTabs, shownTab, type Tab } from "./tabs.ts";

export const useTabs = create<Tabs>(() => restoreTabs(vscode.getState<{ tabs?: unknown }>()?.tabs));

const drafted = (key: string) => key in useDrafts.getState().drafts;
const set = (next: (tabs: Tabs) => Tabs) => useTabs.setState((tabs) => next(tabs), true);

export const showTab = (tab: Omit<Tab, "kept">) => set((tabs) => shownTab(tabs, tab, drafted));
export const keepTab = (key: string) => set((tabs) => keptTab(tabs, key));
export const renameTab = (from: string, to: string, name: string) => set((tabs) => renamedTab(tabs, from, to, name, drafted));

/** Told as a tab is closed: the editor lets its model go. */
export const closed = new Set<(key: string) => void>();

/** `false`: it has a draft, or is not open. */
export function closeTab(key: string): boolean {
  const tabs = useTabs.getState();
  const next = closedTab(tabs, key, drafted);
  if (next === tabs) return false;
  useTabs.setState(next, true);
  closed.forEach((told) => told(key));
  return true;
}

useDrafts.subscribe(({ drafts }, { drafts: before }) => {
  if (drafts !== before) set((tabs) => draftTabs(tabs, Object.values(drafts)));
});
set((tabs) => draftTabs(tabs, Object.values(useDrafts.getState().drafts)));
