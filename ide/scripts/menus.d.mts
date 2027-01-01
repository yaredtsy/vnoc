import type { Menus } from "../shell/entries.ts";

export const MENUS: (keyof Menus)[];
export function menusOf(manifest: unknown): Menus;
