// A line above the code of the code editor: what happened to the draft or why the code takes no typing, and the buttons for it. The words are a card's
// (`state/draftRules.ts`).

export interface Action {
  label: string;
  tip: string;
  run(): void;
}

export function Line({ text, actions = [], error = false }: { text: string; actions?: Action[]; error?: boolean }) {
  return (
    <div className={error ? "note error" : "note"} role="status">
      <span>{text}</span>
      {actions.map((a) => (
        <button key={a.label} title={a.tip} onClick={a.run}>
          {a.label}
        </button>
      ))}
    </div>
  );
}
