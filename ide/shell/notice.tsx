// The sentences of the shell. A command in one (`vnoc ui`) is written between backticks, as in the documentation, and drawn as code.

export function Sentence({ text }: { text: string }) {
  return <p>{text.split("`").map((part, at) => (at % 2 === 1 ? <code key={at}>{part}</code> : part))}</p>;
}

/** A sentence over the whole window, with one button at most. */
export function Notice({ text, button, run }: { text: string; button?: string; run?(): void }) {
  return (
    <div className="notice" role="alert">
      <div className="box">
        <Sentence text={text} />
        {button !== undefined && <button onClick={run}>{button}</button>}
      </div>
    </div>
  );
}

export const STOPPED = "V-NOC stopped. Run `vnoc ui` to start it again.";
export const NO_KEY_SENTENCE = "Run `vnoc ui` in your project to open this page.";
