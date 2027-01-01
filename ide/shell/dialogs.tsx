import { type KeyboardEvent, type RefObject, useCallback, useEffect, useRef, useState } from "react";

import type { Answered, Asked } from "../wire.ts";
import { Icon } from "./icon.tsx";
import { filterRows } from "./lists.ts";
import { Sentence } from "./notice.tsx";

// What VS Code drew for a command (docs/38-standalone/04-the-shell.md §2): messages at the bottom right, and one question, list or box at a time, over
// the window. It answers by the number the server gave. Everything here is text, never HTML: names of files and functions come from the folder.

/** A message the server sent, or a text the browser would not take to the clipboard. */
export type Entry = Asked | { ask: number; kind: "copy"; text: string };
type Of<K extends Entry["kind"]> = Extract<Entry, { kind: K }>;
type Answer = (ask: number, value?: Extract<Answered, { answer: number }>["value"]) => void;

const SHOWN = 5;
/** how long a message that is not an error and has no button stays */
const GOES_MS = 10_000;

/** What is open: what the server asks is added to it, and what is answered leaves it. */
export function useAsks(send: (message: Answered) => void) {
  const [entries, setEntries] = useState<Entry[]>([]);
  const copies = useRef(0);

  const receive = useCallback((asked: Asked) => {
    setEntries((held) => {
      if (asked.kind === "done") return held.filter((e) => e.ask !== asked.ask);
      // the same number again: what is open has other words
      return held.some((e) => e.ask === asked.ask) ? held.map((e) => (e.ask === asked.ask ? asked : e)) : [...held, asked];
    });
  }, []);
  const clear = useCallback(() => setEntries([]), []);
  const answer: Answer = useCallback(
    (ask, value) => {
      setEntries((held) => held.filter((e) => e.ask !== ask));
      if (ask > 0) send({ answer: ask, value });
    },
    [send],
  );
  /** the browser would not take a text: a message shows it, with a button */
  const copyBy = useCallback((text: string) => setEntries((held) => [...held, { ask: -++copies.current, kind: "copy", text }]), []);

  return { entries, receive, clear, answer, copyBy };
}

// ── messages ──────────────────────────────────────────────────────────────────────────────────────────────────────────

const LEVEL_ICON = { info: "info", warn: "warning", error: "error" } as const;

function Said({ entry, answer }: { entry: Of<"say">; answer: Answer }) {
  const [over, setOver] = useState(false);
  const goes = entry.level !== "error" && entry.buttons.length === 0 && !over;
  useEffect(() => {
    if (!goes) return;
    const timer = setTimeout(() => answer(entry.ask), GOES_MS);
    return () => clearTimeout(timer);
  }, [goes, answer, entry.ask]);
  return (
    <div className={`box message ${entry.level}`} role={entry.level === "error" ? "alert" : "status"} onMouseEnter={() => setOver(true)} onMouseLeave={() => setOver(false)}>
      <Icon name={LEVEL_ICON[entry.level]} />
      <div className="body">
        <p>{entry.text}</p>
        {entry.buttons.length > 0 && (
          <div className="buttons">
            {entry.buttons.map((button) => (
              <button key={button} onClick={() => answer(entry.ask, button)}>
                {button}
              </button>
            ))}
          </div>
        )}
      </div>
      <button className="close" aria-label="Close" title="Close" onClick={() => answer(entry.ask)}>
        <Icon name="close" />
      </button>
    </div>
  );
}

function Copy({ entry, answer }: { entry: Of<"copy">; answer: Answer }) {
  return (
    <div className="box message" role="status">
      <Icon name="copy" />
      <div className="body">
        <p>The browser did not take this to the clipboard:</p>
        <pre>{entry.text}</pre>
        <div className="buttons">
          <button onClick={() => void navigator.clipboard.writeText(entry.text).then(() => answer(entry.ask), () => {})}>Copy</button>
        </div>
      </div>
      <button className="close" aria-label="Close" title="Close" onClick={() => answer(entry.ask)}>
        <Icon name="close" />
      </button>
    </div>
  );
}

export function Messages({ entries, answer }: { entries: Entry[]; answer: Answer }) {
  const messages = entries.filter((e) => e.kind === "say" || e.kind === "copy" || e.kind === "progress").slice(-SHOWN);
  return messages.map((entry) => {
    if (entry.kind === "say") return <Said key={entry.ask} entry={entry} answer={answer} />;
    if (entry.kind === "copy") return <Copy key={entry.ask} entry={entry} answer={answer} />;
    return (
      <div key={entry.ask} className="box message progress" role="status">
        <Icon name="loading" />
        <div className="body">
          <p>{entry.title}</p>
        </div>
      </div>
    );
  });
}

// ── one question, list or box at a time ──────────────────────────────────────────────────────────────────────────────

/** Takes the keyboard while it is there, and gives it back to where it came from: a frame, or a part of the shell. */
export function useKeyboard(first: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const from = document.activeElement as HTMLElement | null;
    first.current?.focus();
    if (first.current instanceof HTMLInputElement) first.current.select();
    return () => {
      if (from?.isConnected) from.focus();
    };
  }, [first]);
}

/** Escape closes; Tab stays in it. */
export function keys(dismiss: () => void) {
  return (e: KeyboardEvent<HTMLDivElement>) => {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      return dismiss();
    }
    if (e.key !== "Tab") return;
    const all = [...e.currentTarget.querySelectorAll<HTMLElement>("input, button, [tabindex]")];
    const at = all.indexOf(document.activeElement as HTMLElement);
    e.preventDefault();
    all[(at + (e.shiftKey ? -1 : 1) + all.length) % all.length]?.focus();
  };
}

function Confirm({ entry, answer }: { entry: Of<"confirm">; answer: Answer }) {
  const first = useRef<HTMLButtonElement>(null);
  useKeyboard(first);
  return (
    <div className="modal" role="alertdialog" aria-modal="true" aria-labelledby="ask-text" aria-describedby={entry.detail ? "ask-detail" : undefined} onKeyDown={keys(() => answer(entry.ask))}>
      <div className={`question${entry.warn ? " warn" : ""}`}>
        {entry.warn && <Icon name="warning" />}
        <p id="ask-text">{entry.text}</p>
      </div>
      {entry.detail !== undefined && (
        <p id="ask-detail" className="detail">
          {entry.detail}
        </p>
      )}
      <div className="buttons">
        {entry.buttons.map((button, at) => (
          <button key={button} ref={at === 0 ? first : undefined} onClick={() => answer(entry.ask, button)}>
            {button}
          </button>
        ))}
        <button className="secondary" onClick={() => answer(entry.ask)}>
          Cancel
        </button>
      </div>
    </div>
  );
}

function Pick({ entry, answer, send }: { entry: Of<"pick">; answer: Answer; send(message: Answered): void }) {
  const box = useRef<HTMLInputElement>(null);
  useKeyboard(box);
  const [query, setQuery] = useState("");
  const [chosen, setChosen] = useState(() => entry.items.findIndex((i) => i.picked));
  const rows = filterRows(entry.items, query, entry.match ?? []);
  const active = rows.includes(chosen) && !entry.items[chosen].heading ? chosen : (rows.find((at) => !entry.items[at].heading) ?? -1);
  const list = useRef<HTMLUListElement>(null);

  useEffect(() => {
    if (active < 0) return;
    send({ active: entry.ask, value: active });
    list.current?.querySelector(`#row-${active}`)?.scrollIntoView({ block: "nearest" });
  }, [active, entry.ask, send]);

  /** `by` rows that can be picked, further down (negative: up), around the end */
  const move = (by: number) => {
    const can = rows.filter((at) => !entry.items[at].heading);
    if (can.length > 0) setChosen(can[(can.indexOf(active) + by + can.length) % can.length]);
  };

  return (
    <div className="modal" role="dialog" aria-modal="true" aria-labelledby="ask-title" onKeyDown={keys(() => answer(entry.ask))}>
      <h2 id="ask-title">{entry.title}</h2>
      <input
        ref={box}
        role="combobox"
        aria-labelledby="ask-title"
        aria-expanded="true"
        aria-controls="ask-list"
        aria-activedescendant={active >= 0 ? `row-${active}` : undefined}
        placeholder={entry.placeholder}
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "ArrowDown" || e.key === "ArrowUp") {
            e.preventDefault();
            move(e.key === "ArrowDown" ? 1 : -1);
          } else if (e.key === "Enter" && !e.nativeEvent.isComposing) {
            e.preventDefault();
            if (active >= 0) answer(entry.ask, active);
          }
        }}
      />
      <ul id="ask-list" role="listbox" aria-labelledby="ask-title" ref={list}>
        {rows.map((at) => {
          const item = entry.items[at];
          if (item.heading)
            return (
              <li key={at} className="heading" role="presentation">
                {item.label}
              </li>
            );
          return (
            <li key={at} id={`row-${at}`} role="option" aria-selected={at === active} onMouseMove={() => setChosen(at)} onMouseDown={(e) => e.preventDefault()} onClick={() => answer(entry.ask, at)}>
              {item.icon !== undefined && <Icon name={item.icon} />}
              <span className="label">{item.label}</span>
              {item.description !== undefined && <span className="description">{item.description}</span>}
              {item.detail !== undefined && <span className="detail">{item.detail}</span>}
            </li>
          );
        })}
        {rows.length === 0 && <li className="heading">Nothing matches.</li>}
      </ul>
    </div>
  );
}

function Input({ entry, answer, send }: { entry: Of<"input">; answer: Answer; send(message: Answered): void }) {
  const box = useRef<HTMLInputElement>(null);
  useKeyboard(box);
  const [text, setText] = useState(entry.value);
  const [choice, setChoice] = useState(0);
  /** the person has typed, or pressed Enter: from then on a problem is said */
  const [touched, setTouched] = useState(false);
  /** Enter was pressed, and the words of the text that is there have not come yet */
  const [waiting, setWaiting] = useState(false);
  /** the words of the text that is there have come; those of an older one are not drawn */
  const fresh = entry.at.value === text && entry.at.choice === choice;
  const [drawn, setDrawn] = useState(entry.words);
  if (fresh && drawn !== entry.words) setDrawn(entry.words);
  const words = fresh ? entry.words : drawn;

  const submit = () => {
    if (!fresh) return setWaiting(true);
    if (words.problem === undefined) return answer(entry.ask, { value: text, choice });
    setTouched(true);
  };

  useEffect(() => {
    if (!waiting || !fresh) return;
    setWaiting(false);
    submit();
  });

  const ask = (value: string, presses: number) => send({ typing: entry.ask, value, choice: presses });

  return (
    <div className="modal" role="dialog" aria-modal="true" aria-labelledby="ask-title" onKeyDown={keys(() => answer(entry.ask))}>
      <h2 id="ask-title">{words.title}</h2>
      <div className="field">
        <input
          ref={box}
          aria-labelledby="ask-title"
          aria-describedby="ask-prompt"
          aria-invalid={touched && words.problem !== undefined}
          value={text}
          onChange={(e) => {
            setText(e.target.value);
            setTouched(true);
            setWaiting(false);
            ask(e.target.value, choice);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.nativeEvent.isComposing) {
              e.preventDefault();
              submit();
            }
          }}
        />
        {words.button !== undefined && (
          <button
            className="icon"
            aria-label={words.button.tooltip}
            title={words.button.tooltip}
            onClick={() => {
              setChoice(choice + 1);
              ask(text, choice + 1);
              box.current?.focus();
            }}
          >
            <Icon name={words.button.icon} />
          </button>
        )}
      </div>
      <p id="ask-prompt" className="detail">
        {words.prompt}
      </p>
      {touched && words.problem !== undefined && (
        <p className="problem" role="alert">
          {words.problem}
        </p>
      )}
    </div>
  );
}

/** The first question that waits; the next one comes when it is answered. Nothing under it takes the mouse. */
export function Modal({ entries, answer, send }: { entries: Entry[]; answer: Answer; send(message: Answered): void }) {
  const entry = entries.find((e) => e.kind === "confirm" || e.kind === "pick" || e.kind === "input");
  if (!entry) return null;
  return (
    <div className="backdrop" key={entry.ask}>
      {entry.kind === "confirm" && <Confirm entry={entry} answer={answer} />}
      {entry.kind === "pick" && <Pick entry={entry} answer={answer} send={send} />}
      {entry.kind === "input" && <Input entry={entry} answer={answer} send={send} />}
    </div>
  );
}

/** The shell's own question, with one button and Cancel: *Trust This Folder*. */
export function Question({ text, button, run, cancel }: { text: string; button: string; run(): void; cancel(): void }) {
  const first = useRef<HTMLButtonElement>(null);
  useKeyboard(first);
  return (
    <div className="backdrop">
      <div className="modal" role="alertdialog" aria-modal="true" aria-labelledby="own-text" onKeyDown={keys(cancel)}>
        <div className="question" id="own-text">
          <Sentence text={text} />
        </div>
        <div className="buttons">
          <button ref={first} onClick={run}>
            {button}
          </button>
          <button className="secondary" onClick={cancel}>
            Cancel
          </button>
        </div>
      </div>
    </div>
  );
}
