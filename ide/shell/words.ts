import type { NoticeKind } from "../wire.ts";

/** The core's sentence for a folder that is not trusted names a setting of VS Code: the shell has its own (docs/38-standalone/03-the-server.md §4). */
export const UNTRUSTED = "This needs programs that the folder can choose, such as Rust build scripts. Trust it only if you trust its code.";

/** What a notice says, from its kind and the core's sentence. */
export const noticeText = (kind: NoticeKind, text: string): string => (kind === "untrusted" ? UNTRUSTED : text);
