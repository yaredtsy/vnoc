// The splitter between the tree and the TASKS section: the same arithmetic as the TOURS section's (`../tours/split.ts`), with its own default share and its own saved share.

import { dragTours, toursShare } from "../tours/split.ts";

/** The share of the view's height the section has until it is dragged: less than the tours', which are read a line at a time. */
export const DEFAULT_TASKS_SHARE = 0.3;

export const dragTasks = dragTours;
export const tasksShare = (total: number, height: number): number => (total > 0 ? toursShare(total, height) : DEFAULT_TASKS_SHARE);
