// The loads of this page's frame. By these a page knows that it wrote the host's copy of its drafts last (`draftRules.ts`, `startDrafts`). Whoever saves the
// page's state keeps `draftIds` in it: `view.ts` for the canvas and the docs tab, `code/state.ts` for the code editor.

import { vscode } from "../host.ts";

const saved = vscode.getState<{ draftIds?: string[] }>()?.draftIds ?? [];

/** This load of the page. */
export const pageLoad = `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
export const earlierLoads: readonly string[] = saved;
export const draftIds: string[] = [...saved, pageLoad].slice(-20);
