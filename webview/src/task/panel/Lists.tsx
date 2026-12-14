import { BarButton } from "@/components/BarButton.tsx";
import { Button } from "@/components/ui/button.tsx";
import type { TaskSections } from "@vnoc/shared/tasks.ts";
import { editRules } from "../../sidebar/tasks/store.ts";
import { Mono } from "../look/Mono.tsx";
import { request } from "../../host.ts";
import { Line, Section } from "./Section.tsx";

/** The longest document path or rule address drawn whole. */
const LONGEST = 40;

/** **Check** (the command), **Rules** (each line, where it is from as a dim tag at its right) and **Documents** (a link and one line of what each is): docs/29-tasks/screens/02 §6. */
export function Lists({ id, sections, canEditRules }: { id: string; sections: TaskSections; canEditRules: boolean }) {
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
        <Section name="Rules" part="rules">
          {sections.rules.length === 0 && <p className="m-0 text-[12px] text-muted-foreground">No rules yet.</p>}
          {sections.rules.map((rule, i) => (
            <Line key={`${i} ${rule.text}`} part="rule">
              <span className="min-w-0 flex-1 break-words">{rule.text}</span>
              {rule.from !== null &&
                (rule.address ? (
                  <Mono cut={LONGEST} className="flex-none text-[11px] text-muted-foreground">{rule.from}</Mono>
                ) : (
                  <span className="flex-none text-[11px] text-muted-foreground">{rule.from}</span>
                ))}
            </Line>
          ))}
          {/* `✎ Edit rules` (screens/02 §6): the task's own rules.md in an editor tab, saved through the core; a rule from a task above is edited on that task */}
          {canEditRules && (
            <div className="flex justify-end pt-1">
              <Button type="button" variant="ghost" size="xs" data-part="edit-rules" onClick={() => editRules(id)}>
                ✎ Edit rules
              </Button>
            </div>
          )}
        </Section>
      )}
      {sections.documents.length > 0 && (
        <Section name="Documents" part="documents">
          {sections.documents.map((doc) => (
            <Line key={`${doc.at} ${doc.name}`} part="document">
              {doc.unknown ? <Mono className="flex-none">{doc.at}</Mono> : <Mono cut={LONGEST} className="flex-none">{doc.at}</Mono>}
              <span className={doc.unknown ? "min-w-0 flex-1 truncate text-[color:var(--vscode-editorWarning-foreground,#cca700)]" : "min-w-0 flex-1 truncate text-muted-foreground"}>{doc.why}</span>
              {doc.because !== "" && <span className="flex-none text-[11px] text-muted-foreground">{doc.because}</span>}
            </Line>
          ))}
        </Section>
      )}
    </>
  );
}

/**
 * **Fields** (docs/29-tasks/screens/02 §6): the id (copyable), the unit's kind, labels, who made it and when, the skills that hold and which agent and model (`[run]`). Words in the window's font; the id is the
 * editor's.
 */
export function Fields({ sections }: { sections: TaskSections }) {
  const f = sections.fields;
  return (
    <Section name="Fields" part="fields">
      <Line part="fields-line" className="flex-wrap">
        <span className="text-muted-foreground">id</span>
        <Mono>{f.id}</Mono>
        <BarButton icon="copy" label="Copy the id" data-part="copy-id" className="size-[16px]" onClick={() => void request("copyText", { text: f.id }).catch(() => {})} />
        {f.kind !== null && <span>· {f.kind}</span>}
        {f.labels.map((label) => (
          <span key={label.key} data-part="label">
            · <span className="text-muted-foreground">{label.key}</span> {label.value}
          </span>
        ))}
        {f.made !== null && (
          <span data-part="made">
            · {f.made.how} by {f.made.by} <span className="text-muted-foreground tabular-nums">{f.made.when}</span>
          </span>
        )}
        {f.with !== null && <span data-part="with">· with {f.with}</span>}
      </Line>
      {f.skills.map((skill) => (
        <Line key={skill.name} part="skill">
          <span className="text-muted-foreground">skill</span>
          <span>{skill.name}</span>
          <span className="text-[11px] text-muted-foreground">{skill.because}</span>
        </Line>
      ))}
    </Section>
  );
}
