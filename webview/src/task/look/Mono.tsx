import type { ReactNode } from "react";

import { cn } from "@/lib/utils.ts";
import { cutMiddle } from "./cut.ts";

/**
 * An address, a command or an id: **the only text in the editor's font** (docs/29-tasks/screens/02 §4). `cut` draws a long address cut in the middle (§9); the whole is the tooltip. Words are not set in this
 * component: they stay in the window's font.
 */
export function Mono({ children, cut, className }: { children: string; cut?: number; className?: string }): ReactNode {
  return (
    <span data-mono title={cut !== undefined && children.length > cut ? children : undefined} className={cn("font-[family-name:var(--editor-font)]", className)}>
      {cut === undefined ? children : cutMiddle(children, cut)}
    </span>
  );
}
