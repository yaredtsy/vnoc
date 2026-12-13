import { useEffect, useRef } from "react";

/**
 * A field edited in place (docs/29-tasks/build/05 TK24a): the words so far in a box, `Enter` keeps what is typed, `Escape` cancels, and so does a click away. It is only the box: whether the
 * task allows the edit is the core's (`allows`), what the edit does is the core's, and a refusal is shown by the host as a message.
 */
export function InPlace({ initial, label, onKeep, onCancel }: { initial: string; label: string; onKeep: (text: string) => void; onCancel: () => void }) {
  const box = useRef<HTMLInputElement>(null);
  useEffect(() => {
    box.current?.focus();
    box.current?.select();
  }, []);
  return (
    <input
      ref={box}
      type="text"
      aria-label={label}
      data-part="in-place"
      defaultValue={initial}
      className="min-w-0 flex-1 rounded-sm border border-[color:var(--ring)] bg-[color:var(--vscode-input-background,transparent)] px-1 text-[13px] text-foreground outline-none"
      onKeyDown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          onKeep(e.currentTarget.value);
        } else if (e.key === "Escape") {
          e.preventDefault();
          e.stopPropagation();
          onCancel();
        }
      }}
      onBlur={onCancel}
    />
  );
}
