import type { TaskSections } from "@vnoc/shared/tasks.ts";
import { Line, Section } from "./Section.tsx";

const WARNING = "text-[color:var(--vscode-editorWarning-foreground,#cca700)]";

/**
 * What a person reads first, above the why (docs/29-tasks/screens/02 §6, as in the agent's brief): the line you sent the task back with, what an agent left when it handed the task back, and what changed in
 * what it was planned against. Each only when there is one.
 */
export function Notices({ sections }: { sections: TaskSections }) {
  const { sent_back: sent, handoff, changed_since: changed } = sections;
  return (
    <>
      {sent && (
        <Section name="Sent back" part="sent-back">
          <Line part="sent-back-line" className="flex-wrap">
            <span className={WARNING}>by {sent.by}</span>
            <span className="text-muted-foreground tabular-nums">{sent.when}</span>
            <span className="min-w-0 break-words">“{sent.text}”</span>
          </Line>
        </Section>
      )}
      {handoff && (
        <Section name="Handoff" part="handoff">
          {(
            [
              ["next", handoff.next],
              ["tried", handoff.tried],
              ["watch out", handoff.watch_out],
            ] as const
          ).map(([label, text]) =>
            text === null ? null : (
              <Line key={label} part="handoff-line">
                <span className="flex-none text-muted-foreground">{label}</span>
                <span className="min-w-0 break-words">{text}</span>
              </Line>
            ),
          )}
          {handoff.branch !== null && (
            <Line part="handoff-line">
              <span className="flex-none text-muted-foreground">branch</span>
              <span className="min-w-0 font-[family-name:var(--editor-font)]" data-mono>
                {handoff.branch}
              </span>
            </Line>
          )}
          <Line className="text-muted-foreground">
            <span>
              {handoff.why} · {handoff.by}
            </span>
            <span className="tabular-nums">{handoff.when}</span>
          </Line>
        </Section>
      )}
      {changed.length > 0 && (
        <Section name="Changed since planned" part="changed-since">
          {changed.map((line) => (
            <Line key={line}>
              <span className="min-w-0 break-words">{line}</span>
            </Line>
          ))}
        </Section>
      )}
    </>
  );
}
