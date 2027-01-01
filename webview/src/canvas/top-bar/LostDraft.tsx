import { useEffect, useRef } from "react";

import { Button } from "@/components/ui/button.tsx";
import { useCalls } from "@/state/calls.ts";
import { useData } from "@/state/data.ts";
import { useDrafts } from "@/state/drafts.ts";
import { copyDraft, discardDraft, openInEditor } from "@/state/edit.ts";
import { closeLostDraft, useLostDraft } from "@/state/showDraft.ts";
import { callLookup } from "@vnoc/shared/calls.ts";
import { lost, lostSentence, lostTitle } from "./lostDraft.ts";

/**
 * The box of a draft that has no card to be shown in (docs/17-edit-in-canvas.md §7), under the bar's count: what became of the card, the draft's text as plain text, and
 * Open in Editor, Copy Draft, Discard. Only Discard removes the draft; Escape and × close the box and keep it. When the card can be shown again the box goes: the draft is
 * in its card.
 */
export function LostDraft() {
  const key = useLostDraft((s) => s.key);
  const draft = useDrafts((s) => (key === null ? undefined : s.drafts[key]));
  const tree = useData((s) => s.structure?.root ?? null);
  const trees = useCalls((s) => s.trees);
  const why = draft ? lost(draft, tree, callLookup(trees)) : null;
  const open = why !== null;
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (key !== null && !open) closeLostDraft();
  }, [key, open]);
  useEffect(() => {
    if (!open) return;
    box.current?.focus({ preventScroll: true });
    // heard first, so that nothing else on the canvas takes the key; a card's code keeps its own Escape
    const close = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || (e.target as Element).closest?.(".monaco-editor")) return;
      e.preventDefault();
      e.stopPropagation();
      closeLostDraft();
    };
    window.addEventListener("keydown", close, true);
    return () => window.removeEventListener("keydown", close, true);
  }, [open, key]);

  if (!draft || why === null) return null;
  return (
    <div ref={box} tabIndex={-1} role="dialog" aria-label={lostTitle(draft)} className="absolute top-full right-2 z-50 mt-1 flex w-[420px] max-w-[calc(100%-16px)] flex-col gap-2 rounded-md border border-border bg-popover p-3 text-popover-foreground shadow-md outline-none">
      <div className="flex items-center gap-2">
        <span className="min-w-0 flex-1 truncate font-semibold">{lostTitle(draft)}</span>
        <Button variant="ghost" size="icon-xs" aria-label="Close" title="Close (Escape). The draft is kept" onClick={closeLostDraft}>
          ×
        </Button>
      </div>
      <p className="text-[12px] text-muted-foreground">{lostSentence(draft, why)}</p>
      <pre className="max-h-64 select-text overflow-auto rounded border border-border p-2 font-mono text-[11px] leading-[18px]">{draft.text}</pre>
      <div className="flex gap-1.5">
        <Button variant="secondary" size="xs" onClick={() => openInEditor(draft.key)}>
          Open in Editor
        </Button>
        <Button variant="secondary" size="xs" onClick={() => copyDraft(draft.key)}>
          Copy Draft
        </Button>
        <span className="flex-1" />
        <Button variant="secondary" size="xs" onClick={() => discardDraft(draft.key)}>
          Discard
        </Button>
      </div>
    </div>
  );
}
