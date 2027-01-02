import { ATTRIBUTE, contextOf } from "./context.ts";
import { type FromBridge, isToBridge } from "./frameMessages.ts";
import { isSearchKey, onMac } from "./keys.ts";
import { themes } from "./theme.ts";

// The script in front of each page, in its frame (docs/38-standalone/04-the-shell.md §1): what a VS Code webview gives a page and a browser does not. The
// pages run unchanged over it.

/** What the page keeps across a reload of its frame: by project and page, which is what the path of the frame says. */
const KEY = `vnoc:${location.pathname}`;
let acquired = false;

(window as unknown as { acquireVsCodeApi(): unknown }).acquireVsCodeApi = () => {
  if (acquired) throw new Error("An instance of the VS Code API has already been acquired");
  acquired = true;
  return {
    postMessage: (message: unknown) => window.parent.postMessage(message, location.origin),
    getState: () => {
      const text = sessionStorage.getItem(KEY);
      return text === null ? undefined : (JSON.parse(text) as unknown);
    },
    setState: <T>(state: T): T => {
      try {
        if (state === undefined) sessionStorage.removeItem(KEY);
        else sessionStorage.setItem(KEY, JSON.stringify(state));
      } catch (e) {
        console.warn("V-NOC: the page's state could not be kept", e); // no room left
        // what was kept before is older than what the page holds: after a reload it would pass for the newest, over the server's copy of the drafts
        sessionStorage.removeItem(KEY);
      }
      return state;
    },
  };
};

// the colours of the HTML, and from then on the shell's: a frame believes its parent and nobody else (a frame inside it, an HTML doc's, can post anything)
const theme = themes();
window.addEventListener(
  "message",
  (e: MessageEvent) => {
    if (e.source !== window.parent || e.origin !== location.origin || !isToBridge(e.data)) return;
    e.stopImmediatePropagation();
    theme(e.data.theme);
  },
  true,
);

// An answer or an event is the host's only when the shell sent it: a frame inside this page (an HTML doc's, or one it made) can post anything. Registered
// before the page's own listeners, so what is stopped here they never hear. What the doc's frame says to the doc panel has other names and passes.
window.addEventListener(
  "message",
  (e: MessageEvent) => {
    const type = (e.data as { type?: unknown } | null)?.type;
    if ((type === "res" || type === "event") && e.source !== window.parent) e.stopImmediatePropagation();
  },
  true,
);

const say = (message: FromBridge) => window.parent.postMessage(message, location.origin);

/** Our menu for what is there, when it says there is one: `preventDefaultContextMenuItems`. Else the browser's own, so that text in a doc can be copied. */
function menu(element: Element, x: number, y: number): boolean {
  const context = contextOf(element);
  if (!context?.preventDefaultContextMenuItems) return false;
  say({ vnocBridge: "menu", x, y, context });
  return true;
}

// heard after the page's own listeners: one that has its own menu keeps it. An HTML doc's frame has no bridge, and is not touched
window.addEventListener("contextmenu", (e) => {
  if (e.defaultPrevented || !(e.target instanceof Element)) return;
  if (menu(e.target, e.clientX, e.clientY)) e.preventDefault();
});

/** The element the keyboard is at: the row a list names, and the card inside a node of the canvas. */
function atKeyboard(): Element | null {
  const focused = document.activeElement;
  const named = focused?.getAttribute("aria-activedescendant");
  const element = (named ? document.getElementById(named) : null) ?? focused;
  return element?.closest(".react-flow__node")?.querySelector(`[${ATTRIBUTE}]`) ?? element;
}

// the menu key and Shift+F10 open it there; the browser's own `contextmenu` for them would be at the focused element, which is not always the row
window.addEventListener("keydown", (e) => {
  if (e.defaultPrevented || (e.key !== "ContextMenu" && !(e.shiftKey && e.key === "F10"))) return;
  const element = atKeyboard();
  if (!element) return;
  const at = element.getBoundingClientRect();
  if (menu(element, at.left + Math.min(at.width / 2, 24), Math.min(at.bottom, window.innerHeight))) e.preventDefault();
});

// before the page hears it: an editor in it would take the key
window.addEventListener(
  "keydown",
  (e) => {
    if (!isSearchKey(e, onMac())) return;
    e.preventDefault();
    e.stopPropagation();
    say({ vnocBridge: "search" });
  },
  true,
);

// the browser's own Save would save the frame's HTML; the page has heard the key by now
window.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && !e.altKey && e.key.toLowerCase() === "s") e.preventDefault();
});

export {};
