// The keys of the window, which the shell and every frame answer to the same way (docs/38-standalone/04-the-shell.md §1).

interface Pressed {
  code: string;
  metaKey: boolean;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  getModifierState(key: string): boolean;
}

/** Search is `⌘⌥N` on a Mac and `Ctrl+Alt+N` elsewhere. By `code`: with Alt a Mac types another letter. Not with AltGraph, which types one on some keyboards. */
export const isSearchKey = (e: Pressed, mac: boolean): boolean =>
  e.code === "KeyN" && e.altKey && !e.shiftKey && !e.getModifierState("AltGraph") && (mac ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey);

export const onMac = () => /Mac/.test(navigator.platform);
