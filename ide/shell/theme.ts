import type { Theme } from "../wire.ts";

// The colours, on the side of a document (the shell, or a page in its frame): the values of theme.css are chosen by `data-theme` on <html>, and the pages
// read the class VS Code puts on <body>. The server writes both into the HTML, so that nothing is drawn in other colours first.

const DARK = "(prefers-color-scheme: dark)";

/** Sets a theme now, and follows the computer while the theme is its. */
export function themes(): (theme: Theme) => void {
  const computer = matchMedia(DARK);
  const put = () => {
    const theme = document.documentElement.dataset.theme;
    const dark = theme === "dark" || (theme !== "light" && computer.matches);
    // one change of the class, and none when it is the same: the pages watch it
    if (document.body.classList.contains(dark ? "vscode-dark" : "vscode-light")) return;
    document.body.classList.remove("vscode-dark", "vscode-light");
    document.body.classList.add(dark ? "vscode-dark" : "vscode-light");
  };
  computer.addEventListener("change", put);
  return (theme) => {
    document.documentElement.dataset.theme = theme;
    put();
  };
}
