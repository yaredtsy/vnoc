import type { Theme } from "../wire.ts";

// What the bridge says to the shell, beside what a page posts. The shell keeps these: nothing of them goes to the server as a page's message.

export type FromBridge =
  /** a right-click, or the menu key: where, in the frame, and what was said of what is there */
  | { vnocBridge: "menu"; x: number; y: number; context: Record<string, unknown> }
  | { vnocBridge: "search" };

/** What the shell says to the bridge of a frame, which takes it from its parent only. */
export type ToBridge = { vnocShell: "theme"; theme: Theme };

export const isFromBridge = (data: unknown): data is FromBridge => typeof data === "object" && data !== null && typeof (data as { vnocBridge?: unknown }).vnocBridge === "string";

export const isToBridge = (data: unknown): data is ToBridge => {
  const said = data as { vnocShell?: unknown; theme?: unknown } | null;
  return said?.vnocShell === "theme" && (said.theme === "system" || said.theme === "dark" || said.theme === "light");
};
