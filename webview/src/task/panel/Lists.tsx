import { BarButton } from "@/components/BarButton.tsx";
import { Codicon } from "@/components/Codicon.tsx";
import { Button } from "@/components/ui/button.tsx";
import type { TaskDescribedFrom, TaskPanelCounts, TaskSections } from "@vnoc/shared/tasks.ts";
import { request } from "../../host.ts";
import { editRules } from "../../sidebar/tasks/store.ts";
import { Mono } from "../look/Mono.tsx";
import { selectTask, toggleRule, useTaskPanel } from "../store.ts";
import { followSource } from "./follow.ts";
import { Line, Section } from "./Section.tsx";

/** The longest document path or rule address drawn whole. */
const LONGEST = 40;

/**
 * **Check** (the command), **Rules** and **Documents** (docs/29-tasks/screens/02 §6, layout A). A rule is one row: its first line, and where it is from as a dim tag at its right, which is a link: a task's name
 * selects that task, a node's address opens its file (until the canvas reveals nodes). A rule of several lines (a note) shows its first, and a click draws the rest. **✎ Edit rules** is at the head of the block, where
 * the core allows it (`allows.rules`): the task's own `rules.md` in an editor tab; a rule from a task above is edited on that task.
 */
export function Lists({ id, sections, counts, canEditRules }: { id: string; sections: TaskSections; counts: TaskPanelCounts; canEditRules: boolean }) {
  const open = useTaskPanel((s) => s.rulesOpen);
  return (
    <>
      {sections.check !== null && (
        <Section name="Check" part="check">
          <Line>
            <Mono className="rounded-sm bg-[color:var(--code-bg)] px-1">{sections.check}</Mono>
          </Line>
        </Section>
      )}
      {(sections.rules.length > 0 || canEditRules) && (
        <Section
          name="Rules"
          part="rules"
          count={sections.rules.length > 0 ? counts.rules : null}
          action={
            canEditRules && (
              <Button type="button" variant="ghost" size="xs" data-part="edit-rules" onClick={() => editRules(id)}>
                ✎ Edit rules
              </Button>
            )
          }
        >
          {sections.rules.length === 0 && <p className="m-0 text-[12px] text-muted-foreground">No rules yet.</p>}
          {sections.rules.map((rule, i) => {
            const more = rule.lines.length - 1;
            const unfolded = open.includes(i);
            return (
              <div key={`${i} ${rule.lines[0]}`} data-part="rule">
                <Line>
                  <span data-part="rule-line" className="min-w-0 flex-1 break-words">
                    {rule.lines[0]}
                  </span>
                  {more > 0 && (
                    <button type="button" data-part="rule-more" aria-expanded={unfolded} className="flex-none text-[11px] text-muted-foreground hover:text-foreground" onClick={() => toggleRule(i)}>
                      {unfolded ? "▾" : `▸ +${more}`}
                    </button>
                  )}
                  <button type="button" data-part="rule-source" title={rule.source.kind === "node" ? rule.source.address : rule.from} className="max-w-[45%] flex-none truncate text-right text-[11.5px] text-[color:var(--panel-dim)] hover:text-foreground hover:underline" onClick={() => followSource(rule.source)}>
                    {rule.source.kind === "node" ? <Mono cut={LONGEST}>{rule.from}</Mono> : rule.from}
                  </button>
                </Line>
                {unfolded &&
                  rule.lines.slice(1).map((line, k) => (
                    <Line key={k} part="rule-rest" className="pl-4 text-muted-foreground">
                      <span className="min-w-0 break-words">{line}</span>
                    </Line>
                  ))}
              </div>
            );
          })}
        </Section>
      )}
      {sections.documents.length > 0 && (
        <Section name="Documents" part="documents" count={counts.documents}>
          {sections.documents.map((doc) => (
            <Line key={`${doc.at} ${doc.name}`} part="document">
              {doc.unknown ? <Mono className="flex-none">{doc.at}</Mono> : <Mono cut={LONGEST} className="flex-none">{doc.at}</Mono>}
              <span className={doc.unknown ? "min-w-0 flex-1 truncate text-[color:var(--vscode-editorWarning-foreground,#cca700)]" : "min-w-0 flex-1 truncate text-muted-foreground"}>{doc.why}</span>
              {doc.because !== "" && <span className="flex-none text-[11.5px] text-[color:var(--panel-dim)]">{doc.because}</span>}
            </Line>
          ))}
        </Section>
      )}
    </>
  );
}

/** One field of the Fields block: its name dim, its value after it. */
function Field({ name, part, children }: { name: string; part: string; children: React.ReactNode }) {
  return (
    <Line part={part}>
      <span className="w-[64px] flex-none text-muted-foreground">{name}</span>
      <span className="flex min-w-0 flex-wrap items-baseline gap-1.5">{children}</span>
    </Line>
  );
}

/** *(from Store likes)*: the task above that says a line, as a link that selects it. */
function FromAbove({ part, what, from, kind }: { part: string; what: string; from: TaskDescribedFrom | null; kind?: string | null }) {
  // a line that a kind brings says the kind: `(kind spike)`, and with a task above, `(kind bug of Add likes)`; one a task above writes is `(from Add likes)`
  if (from === null) {
    return kind == null ? null : (
      <span data-part={`${part}-kind`} title={`The kind that says ${what}: ${kind}`} className="ml-1.5 text-[12px] text-muted-foreground">
        (kind {kind})
      </span>
    );
  }
  return (
    <button type="button" data-part={part} title={`The task that says ${what}: ${from.title}`} className="ml-1.5 text-[12px] text-muted-foreground underline-offset-2 hover:text-foreground hover:underline" onClick={() => selectTask(from.id)}>
      ({kind == null ? "from" : `kind ${kind} of`} {from.title})
    </button>
  );
}

/**
 * **Fields** (docs/29-tasks/screens/02 §6): the id (copyable), the task's kind, labels, who made it and when, the skills that hold, who it is assigned to and that it writes no code (each with the task above that says it, when it is not the task's own), one to a row. Words in the window's font; the id is
 * the editor's.
 */
export function Fields({ sections }: { sections: TaskSections }) {
  const f = sections.fields;
  return (
    <Section name="Fields" part="fields">
      <Field name="id" part="fields-line">
        <Mono>{f.id}</Mono>
        <BarButton icon="copy" label="Copy the id" data-part="copy-id" className="size-[16px]" onClick={() => void request("copyText", { text: f.id }).catch(() => {})} />
      </Field>
      {f.kind !== null && (
        <Field name="kind" part="field-kind">
          {f.kind_icon !== null && <Codicon name={f.kind_icon} className="mr-1 text-muted-foreground" />}
          <span title={f.kind_description ?? undefined}>{f.kind}</span>
          {f.kind_description !== null && <span className="ml-1.5 text-[12px] text-muted-foreground">{f.kind_description}</span>}
        </Field>
      )}
      {f.labels.map((label) => (
        <Field key={label.key} name={label.key} part="label">
          {label.value}
        </Field>
      ))}
      {f.made !== null && (
        <Field name="made by" part="made">
          <span>
            {f.made.by} <span className="text-muted-foreground tabular-nums">{f.made.when}</span> · {f.made.how}
          </span>
        </Field>
      )}
      {f.assigned !== null && (
        <Field name="assigned" part="assigned">
          <span>{f.assigned}</span>
          <FromAbove part="assigned-from" what="who it is assigned to" from={f.assigned_from} kind={f.assigned_kind} />
        </Field>
      )}
      {f.no_code && (
        <Field name="no-code" part="no-code">
          <span>writes no code</span>
          <FromAbove part="no-code-from" what="that it writes no code" from={f.no_code_from} kind={f.no_code_kind} />
        </Field>
      )}
      {f.lines.map((line) => (
        <Field key={line.name} name={line.name} part={`line-${line.name}`}>
          <span>{line.text}</span>
          <FromAbove part={`line-${line.name}-from`} what={line.name} from={line.from} kind={line.kind} />
        </Field>
      ))}
      {f.instructions.map((instruction) => (
        <Field key={`${instruction.kind}:${instruction.from?.id ?? ""}`} name="instruction" part="instruction">
          <span>{instruction.text}</span>
          <FromAbove part="instruction-from" what="this instruction" from={instruction.from} kind={instruction.kind} />
        </Field>
      ))}
      {f.skills.map((skill) => (
        <Field key={skill.name} name="skill" part="skill">
          <span>{skill.name}</span>
          <span className="text-[11px] text-muted-foreground">{skill.because}</span>
        </Field>
      ))}
    </Section>
  );
}
