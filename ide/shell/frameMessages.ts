// What the bridge says to the shell, beside what a page posts. The shell keeps these: nothing of them goes to the server as a page's message.

export type FromBridge =
  /** a right-click, or the menu key: where, in the frame, and what was said of what is there */
  | { vnocBridge: "menu"; x: number; y: number; context: Record<string, unknown> }
  | { vnocBridge: "search" };

export const isFromBridge = (data: unknown): data is FromBridge => typeof data === "object" && data !== null && typeof (data as { vnocBridge?: unknown }).vnocBridge === "string";
