// The tabs above the path. A click shows the node and a double click keeps its tab; a middle click closes it. One with a draft has a dot where its ✕ is.

import { useEffect, useRef } from "react";

import { useDrafts } from "../state/drafts.ts";
import { keepTab, useTabs } from "./tabStore.ts";

export function TabBar({ show, close }: { show: (key: string) => void; close: (key: string) => void }) {
  const list = useTabs((s) => s.list);
  const front = useTabs((s) => s.front);
  const drafts = useDrafts((s) => s.drafts);
  const strip = useRef<HTMLDivElement>(null);

  // the one in front is in view when they are too many
  useEffect(() => {
    // in braces: it answers a promise in Chrome, which React would take for the effect's end
    strip.current?.querySelector(".front")?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [front, list]);

  if (list.length === 0) return null;
  const go = (at: number) => {
    const tab = list[(at + list.length) % list.length];
    show(tab.key);
    strip.current?.querySelectorAll<HTMLElement>('[role="tab"]')[list.indexOf(tab)]?.focus();
  };
  return (
    <div
      ref={strip}
      className="code-tabs"
      role="tablist"
      aria-label="Open code"
      onWheel={(e) => {
        if (e.deltaX === 0) e.currentTarget.scrollLeft += e.deltaY;
      }}
    >
      {list.map((tab, i) => {
        const drafted = tab.key in drafts;
        return (
          <div
            key={tab.key}
            role="presentation"
            className={["tab", tab.key === front && "front", !tab.kept && "preview", drafted && "drafted"].filter(Boolean).join(" ")}
            title={tab.key.includes("::") ? `${tab.path} › ${tab.key.slice(tab.key.indexOf("::") + 2)}` : tab.path}
            // a middle press would start the browser's scroll
            onMouseDown={(e) => e.button === 1 && e.preventDefault()}
            onAuxClick={(e) => e.button === 1 && close(tab.key)}
          >
            <button
              role="tab"
              aria-selected={tab.key === front}
              tabIndex={tab.key === (front ?? list[0].key) ? 0 : -1}
              onClick={() => show(tab.key)}
              onDoubleClick={() => keepTab(tab.key)}
              onKeyDown={(e) => {
                const to = e.key === "ArrowRight" ? i + 1 : e.key === "ArrowLeft" ? i - 1 : e.key === "Home" ? 0 : e.key === "End" ? list.length - 1 : null;
                if (to !== null) go(to);
                else if (e.key === "Delete") {
                  close(tab.key);
                  // the keyboard was on a tab that is gone: to the one that came
                  setTimeout(() => document.activeElement === document.body && strip.current?.querySelector<HTMLElement>('.front [role="tab"]')?.focus());
                } else return;
                e.preventDefault();
              }}
            >
              {tab.name}
              {drafted && <span className="sr-only">, not saved</span>}
            </button>
            {drafted ? (
              <span className="dot" aria-hidden />
            ) : (
              <button className="x" tabIndex={-1} aria-label={`Close ${tab.name}`} title="Close" onClick={() => close(tab.key)}>
                ✕
              </button>
            )}
          </div>
        );
      })}
    </div>
  );
}
