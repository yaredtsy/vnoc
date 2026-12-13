import { cn } from "@/lib/utils.ts";

/** The role mark (docs/29-tasks/screens/02 §4): `+` creates · `✎` changes · `⊕` adds to · `−` removes · `·` reads. The mark and its word are the core's. */
export function RoleMark({ mark, role, className }: { mark: string; role?: string; className?: string }) {
  return (
    <span data-part="role" aria-label={role} title={role} className={cn("w-3 flex-none text-center text-muted-foreground", className)}>
      {mark}
    </span>
  );
}
