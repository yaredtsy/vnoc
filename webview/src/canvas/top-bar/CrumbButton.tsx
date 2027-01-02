import { Button } from "@/components/ui/button.tsx";
import { cn } from "@/lib/utils.ts";

/**
 * One step of the path, at the editor breadcrumbs' size: 13 px, dim; the current one is foreground and bold and does nothing. Not the kit's `xs` preset
 * (12 px): the sizes are overridden on the default one.
 *
 * When the path is wider than its place, the earlier names give way first (they shrink 100 000 times as fast as the current one, which so loses no part of a
 * pixel before they are at their smallest), then the current one; each ends with `…`. A name of three letters or fewer is never cut. The current one is
 * disabled and still takes the pointer, for its tooltip.
 */
export function CrumbButton({ label, title, current, onClick, onHover }: { label: string; title?: string; current: boolean; onClick: () => void; onHover?: (on: boolean) => void }) {
  return (
    <Button
      variant="ghost"
      className={cn(
        "h-[22px] max-w-40 rounded-[5px] px-1.5 text-[length:var(--font-size)] font-normal text-muted-foreground hover:bg-toolbar-hover hover:text-foreground data-[current=true]:font-semibold data-[current=true]:text-foreground",
        "disabled:pointer-events-auto disabled:cursor-default disabled:opacity-100 disabled:hover:bg-transparent",
        label.length <= 3 ? "shrink-0" : current ? "min-w-7 shrink" : "min-w-9 shrink-[100000]",
      )}
      data-current={current}
      title={title}
      disabled={current}
      onMouseEnter={() => onHover?.(true)}
      onMouseLeave={() => onHover?.(false)}
      onClick={onClick}
    >
      <span className="truncate">{label}</span>
    </Button>
  );
}
