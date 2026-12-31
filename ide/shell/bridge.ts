// The script in front of each page, in its frame (docs/38-standalone/04-the-shell.md §1): what a VS Code webview gives a page and a browser does not. The
// pages run unchanged over it. The right-click menu and the keys of the window are S5.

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
      }
      return state;
    },
  };
};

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

// the browser's own Save would save the frame's HTML; the page has heard the key by now
window.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && !e.altKey && e.key.toLowerCase() === "s") e.preventDefault();
});

export {};
